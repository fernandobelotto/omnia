// Starts and stops what is in "actions". Each command runs inside a Windows job,
// so stopping it (or closing the app) also ends everything the command opened.
use crate::list::Action;
use crate::scan::{now, NO_WINDOW};
use percent_encoding::{percent_decode_str, utf8_percent_encode, AsciiSet, CONTROLS};
use regex::Regex;
use serde::Serialize;
use std::collections::HashMap;
use std::io::Read;
use std::os::windows::{io::AsRawHandle, process::CommandExt};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Arc, LazyLock, Mutex};
use std::time::Duration;
use windows_sys::Win32::Foundation::{CloseHandle, HANDLE};
use windows_sys::Win32::System::JobObjects::*;

const MAX_LOG: usize = 200_000;
static ANSI: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\x1b\[[0-9;?]*[ -/]*[@-~]|\x1b\][^\x07\x1b]*(?:\x07|\x1b\\)|\x1b[()][0-9A-B]|\x1b[=>78]").unwrap());
static URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"https?://(?:localhost|127\.0\.0\.1|\[::1?\]|0\.0\.0\.0):\d+(?:/[^\s"'<>)\]]*)?"#).unwrap()
});

static PORT_IN_USE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)(?:EADDRINUSE|address already in use)[^\n]*?:(\d{2,5})\b|port (\d{2,5}) is (?:already )?in use").unwrap());

struct Job(HANDLE);
unsafe impl Send for Job {}
unsafe impl Sync for Job {}
impl Job {
    fn new(dies_with_us: bool) -> Option<Job> {
        unsafe {
            let h = CreateJobObjectW(std::ptr::null(), std::ptr::null());
            if h.is_null() {
                return None;
            }
            let mut i: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = std::mem::zeroed();
            if dies_with_us {
                i.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
            }
            SetInformationJobObject(h, JobObjectExtendedLimitInformation, &i as *const _ as _, std::mem::size_of_val(&i) as u32);
            Some(Job(h))
        }
    }
}
impl Drop for Job {
    fn drop(&mut self) {
        unsafe { CloseHandle(self.0) };
    }
}

#[derive(Clone, Serialize)]
pub struct Pub {
    pub id: String,
    pub k: String,
    pub i: usize,
    pub st: &'static str,
    pub url: Option<String>,
    pub start: u64,
    pub end: Option<u64>,
    pub cmd: String,
    pub program: bool,
}
struct Proc {
    p: Pub,
    log: String,
    job: Option<Arc<Job>>,
    web: Option<Arc<tiny_http::Server>>,
}
#[derive(Serialize)]
pub struct WithLog {
    #[serde(flatten)]
    p: Pub,
    log: String,
}
pub enum Notice {
    Proc(Pub),
    Reset(String),
    Log(String, String),
}
type Tell = Arc<dyn Fn(Notice) + Send + Sync>;

#[derive(Clone)]
pub struct Procs {
    m: Arc<Mutex<HashMap<String, Proc>>>,
    tell: Tell,
}

/// Removes terminal colors and controls. Keeps in `rest` a sequence that arrived cut in half.
fn clean(t: &str, rest: &mut String) -> String {
    let mut s = std::mem::take(rest) + t;
    if let Some(i) = s.rfind('\x1b') {
        if s.len() - i < 80 && ANSI.find_at(&s, i).is_none() {
            *rest = s.split_off(i);
        }
    }
    let s = ANSI.replace_all(&s, "").replace("\r\n", "\n").replace('\r', "\n");
    s.chars().filter(|c| *c == '\n' || *c == '\t' || *c >= ' ').collect()
}
/// Returns the complete UTF-8 text and leaves in `b` the bytes of a letter cut in half.
fn utf8(b: &mut Vec<u8>) -> String {
    let cut = match std::str::from_utf8(b) {
        Err(e) if e.error_len().is_none() => e.valid_up_to(),
        _ => b.len(),
    };
    let end = b.split_off(cut);
    String::from_utf8_lossy(&std::mem::replace(b, end)).into_owned()
}

impl Procs {
    pub fn new(tell: Tell) -> Self {
        Procs { m: Default::default(), tell }
    }
    pub fn all(&self) -> Vec<WithLog> {
        self.m.lock().unwrap().values().map(|x| WithLog { p: x.p.clone(), log: x.log.clone() }).collect()
    }
    pub fn running(&self) -> Vec<Pub> {
        let mut v: Vec<_> = self.m.lock().unwrap().values().filter(|x| x.p.end.is_none()).map(|x| x.p.clone()).collect();
        v.sort_by_key(|p| p.start);
        v
    }
    pub fn url(&self, id: &str) -> Option<String> {
        self.m.lock().unwrap().get(id)?.p.url.clone()
    }
    fn log(&self, id: &str, t: &str) {
        if t.is_empty() {
            return;
        }
        let mut new = None;
        {
            let mut m = self.m.lock().unwrap();
            let Some(x) = m.get_mut(id) else { return };
            x.log.push_str(t);
            if x.log.len() > MAX_LOG {
                let mut c = x.log.len() - MAX_LOG;
                while !x.log.is_char_boundary(c) {
                    c += 1;
                }
                x.log.drain(..c);
            }
            if x.p.url.is_none() && !x.p.program && x.p.end.is_none() {
                if let Some(u) = URL.find(&x.log).filter(|u| u.end() < x.log.len()) {
                    let u = u.as_str().replace("//0.0.0.0", "//localhost").replace("//[::1]", "//localhost").replace("//[::]", "//localhost");
                    x.p.url = Some(u.trim_end_matches(['.', ',', ';']).to_string());
                    new = Some(x.p.clone());
                }
            }
        }
        (self.tell)(Notice::Log(id.into(), t.into()));
        if let Some(p) = new {
            (self.tell)(Notice::Proc(p));
        }
    }
    fn end(&self, id: &str, code: Option<i32>) {
        let (msg, p) = {
            let mut m = self.m.lock().unwrap();
            let Some(x) = m.get_mut(id).filter(|x| x.p.end.is_none()) else { return };
            x.p.end = Some(now());
            x.p.url = None;
            x.job = None;
            x.web = None;
            let ok = code == Some(0);
            x.p.st = if x.p.st == "stopping" { "stopped" } else if ok { "ended" } else { "error" };
            let msg = match x.p.st {
                "stopped" => tr!("Stopped by you.", "Parado por você."),
                "ended" => tr!("Finished.", "Terminou."),
                _ => {
                    let port = PORT_IN_USE.captures(&x.log).map(|c| tr!("Port {} is already used by another program. Stop the other one and try again.\n", "A porta {} já está sendo usada por outro programa. Pare o outro e tente de novo.\n", c.get(1).or(c.get(2)).map_or("", |m| m.as_str())));
                    tr!("{}Stopped with an error (code {}).", "{}Parou com erro (código {}).", port.unwrap_or_default(), code.map_or("?".into(), |c| c.to_string()))
                }
            };
            (msg, x.p.clone())
        };
        self.log(id, &format!("\n{msg}\n"));
        (self.tell)(Notice::Proc(p));
    }

    pub fn start(&self, k: &str, i: usize, a: &Action, base: &Path) -> Result<(), String> {
        let id = format!("{k}#{i}");
        if self.m.lock().unwrap().get(&id).is_some_and(|x| x.p.end.is_none()) {
            return Err(tr!("It is already running.", "Já está rodando."));
        }
        let dir = a.dir.as_ref().map_or(base.to_path_buf(), |e| base.join(e.replace('/', "\\")));
        if !dir.is_dir() {
            return Err(tr!("Folder not found: {}", "Não encontrei a pasta {}", dir.display()));
        }
        if let Some(n) = a.requires.as_ref().filter(|n| !base.join(n).exists()) {
            return Err(tr!("The file {n} is missing.", "Falta o arquivo {n}."));
        }
        let cmd = a.command.clone().or(a.program.clone()).or(a.page.clone()).unwrap_or_default();
        let program = a.program.is_some();
        let p = Pub { id: id.clone(), k: k.into(), i, st: "running", url: None, start: now(), end: None, cmd: cmd.clone(), program };
        let mut x = Proc { p: p.clone(), log: String::new(), job: None, web: None };

        if let Some(page) = &a.page {
            let s = Arc::new(tiny_http::Server::http("127.0.0.1:0").map_err(|e| tr!("Could not open the page: {e}", "Não consegui abrir a página: {e}"))?);
            let port = s.server_addr().to_ip().map(|e| e.port()).unwrap_or(0);
            x.web = Some(s.clone());
            self.m.lock().unwrap().insert(id.clone(), x);
            (self.tell)(Notice::Reset(id.clone()));
            (self.tell)(Notice::Proc(p));
            const URLSET: &AsciiSet = &CONTROLS.add(b' ').add(b'#').add(b'?').add(b'%').add(b'"').add(b'<').add(b'>');
            self.log(&id, &tr!("{}\nReady at http://127.0.0.1:{port}/{}\n", "{}\nPronto em http://127.0.0.1:{port}/{}\n", dir.display(), utf8_percent_encode(page, URLSET)));
            let (me, root) = (self.clone(), dir.canonicalize().map_err(|e| e.to_string())?);
            std::thread::spawn(move || {
                for q in s.incoming_requests() {
                    let root = root.clone();
                    std::thread::spawn(move || serve_page(&root, port, q));
                }
                me.end(&id, Some(0));
            });
            return Ok(());
        }

        let mut c;
        if program {
            let file = base.join(cmd.replace('/', "\\"));
            if !file.is_file() {
                return Err(tr!("Not found: {}", "Não encontrei {}", file.display()));
            }
            c = Command::new(&file);
            c.current_dir(file.parent().unwrap_or(base)).stdout(Stdio::null()).stderr(Stdio::null());
        } else {
            c = Command::new("cmd.exe");
            c.raw_arg(format!("/d /s /c \"{cmd}\"")).current_dir(&dir).creation_flags(NO_WINDOW);
            c.stdout(Stdio::piped()).stderr(Stdio::piped());
            for (n, v) in [("BROWSER", "none"), ("NO_COLOR", "1"), ("PYTHONUTF8", "1"), ("PYTHONUNBUFFERED", "1"), ("NEXT_TELEMETRY_DISABLED", "1"), ("EXPO_NO_TELEMETRY", "1")] {
                c.env(n, v);
            }
            for n in ["PORT", "FORCE_COLOR", "NODE_OPTIONS"] {
                c.env_remove(n);
            }
        }
        // A game opened from here stays open if the app closes; a server does not.
        let job = Job::new(!program).map(Arc::new);
        let mut f = c.stdin(Stdio::null()).spawn().map_err(|e| tr!("Could not start: {e}", "Não consegui iniciar: {e}"))?;
        if let Some(j) = &job {
            unsafe { AssignProcessToJobObject(j.0, f.as_raw_handle() as HANDLE) };
        }
        x.job = job;
        let pipes: Vec<Box<dyn Read + Send>> =
            [f.stdout.take().map(|s| Box::new(s) as _), f.stderr.take().map(|s| Box::new(s) as _)].into_iter().flatten().collect();
        self.m.lock().unwrap().insert(id.clone(), x);
        (self.tell)(Notice::Reset(id.clone()));
        (self.tell)(Notice::Proc(p));
        self.log(&id, &format!("{}> {cmd}\n", dir.display()));

        // Groups the output in 40 ms blocks so that a chatty command does not freeze the screen.
        let (tx, rx) = std::sync::mpsc::channel::<String>();
        for mut pipe in pipes {
            let tx = tx.clone();
            std::thread::spawn(move || {
                let (mut b, mut partial, mut rest) = ([0u8; 8192], vec![], String::new());
                while let Ok(n) = pipe.read(&mut b) {
                    if n == 0 {
                        break;
                    }
                    partial.extend_from_slice(&b[..n]);
                    let t = clean(&utf8(&mut partial), &mut rest);
                    if !t.is_empty() && tx.send(t).is_err() {
                        break;
                    }
                }
            });
        }
        drop(tx);
        let (me, id2) = (self.clone(), id.clone());
        std::thread::spawn(move || {
            while let Ok(mut t) = rx.recv() {
                std::thread::sleep(Duration::from_millis(40));
                while let Ok(x) = rx.try_recv() {
                    t.push_str(&x);
                }
                me.log(&id2, &t);
            }
        });
        let me = self.clone();
        std::thread::spawn(move || {
            let code = f.wait().ok().and_then(|s| s.code());
            std::thread::sleep(Duration::from_millis(120));
            me.end(&id, code);
        });
        Ok(())
    }
    pub fn stop(&self, id: &str) -> Result<(), String> {
        let (p, job, web) = {
            let mut m = self.m.lock().unwrap();
            let x = m.get_mut(id).filter(|x| x.p.st == "running").ok_or_else(|| tr!("It is not running.", "Não está rodando."))?;
            x.p.st = "stopping";
            (x.p.clone(), x.job.clone(), x.web.clone())
        };
        (self.tell)(Notice::Proc(p));
        if let Some(j) = job {
            unsafe { TerminateJobObject(j.0, 1) };
        }
        if let Some(w) = web {
            w.unblock();
        }
        Ok(())
    }
}

fn mime(p: &Path) -> &'static str {
    match p.extension().map(|e| e.to_string_lossy().to_lowercase()).as_deref() {
        Some("html" | "htm") => "text/html; charset=utf-8",
        Some("js" | "mjs") => "text/javascript",
        Some("css") => "text/css",
        Some("json") => "application/json",
        Some("svg") => "image/svg+xml",
        Some("png") => "image/png",
        Some("jpg" | "jpeg") => "image/jpeg",
        Some("webp") => "image/webp",
        Some("gif") => "image/gif",
        Some("ico") => "image/x-icon",
        Some("wasm") => "application/wasm",
        Some("glb") => "model/gltf-binary",
        Some("mp3") => "audio/mpeg",
        Some("wav") => "audio/wav",
        Some("ogg") => "audio/ogg",
        Some("mp4") => "video/mp4",
        Some("webm") => "video/webm",
        Some("woff2") => "font/woff2",
        Some("txt" | "md") => "text/plain; charset=utf-8",
        _ => "application/octet-stream",
    }
}
/// A path inside the project folder, or nothing if it tries to leave it or to open a hidden file.
fn inside(root: &Path, url: &str) -> Option<PathBuf> {
    let u = percent_decode_str(url.split(['?', '#']).next()?).decode_utf8().ok()?.into_owned();
    if u.split(['/', '\\']).any(|s| s.starts_with('.')) || u.contains(':') {
        return None;
    }
    let mut p = root.join(u.trim_start_matches(['/', '\\']));
    if p.is_dir() {
        p = p.join("index.html");
    }
    p.canonicalize().ok().filter(|c| c.starts_with(root) && c.is_file())
}
fn serve_page(root: &Path, port: u16, q: tiny_http::Request) {
    use tiny_http::{Header, Method, Response, StatusCode};
    let h = |a: &str, b: &str| Header::from_bytes(a, b).unwrap();
    let get = |n: &'static str| q.headers().iter().find(|x| x.field.equiv(n)).map(|x| x.value.as_str().to_string());
    // Only answers to this address: an outside site cannot read the folder by using another name.
    let host = get("Host").unwrap_or_default();
    if host != format!("127.0.0.1:{port}") && host != format!("localhost:{port}") {
        let _ = q.respond(Response::empty(403));
        return;
    }
    if !matches!(q.method(), Method::Get | Method::Head) {
        let _ = q.respond(Response::empty(405));
        return;
    }
    let Some((p, mut f)) = inside(root, q.url()).and_then(|p| std::fs::File::open(&p).ok().map(|f| (p, f))) else {
        let _ = q.respond(Response::from_string("Not found").with_status_code(404));
        return;
    };
    let size = f.metadata().map(|m| m.len()).unwrap_or(0);
    let mut hs = vec![h("Content-Type", mime(&p)), h("Cache-Control", "no-store"), h("Accept-Ranges", "bytes")];
    // Video and audio ask for parts of the file.
    let range = get("Range").and_then(|r| {
        let (a, b) = r.strip_prefix("bytes=")?.split_once('-')?;
        let (a, b) = if a.is_empty() { (size.saturating_sub(b.parse().ok()?), size.saturating_sub(1)) } else { (a.parse().ok()?, b.parse().unwrap_or(u64::MAX).min(size.saturating_sub(1))) };
        (a <= b && a < size).then_some((a, b))
    });
    let (st, n) = match range {
        Some((a, b)) => {
            let _ = std::io::Seek::seek(&mut f, std::io::SeekFrom::Start(a));
            hs.push(h("Content-Range", &format!("bytes {a}-{b}/{size}")));
            (206, b - a + 1)
        }
        None => (200, size),
    };
    let _ = q.respond(Response::new(StatusCode(st), hs, f.take(n), Some(n as usize), None));
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cleans_cut_colors() {
        let mut r = String::new();
        assert_eq!(clean("hi \x1b[3", &mut r), "hi ");
        assert_eq!(clean("2mgreen\x1b[0m\r\nend", &mut r), "green\nend");
        assert!(r.is_empty());
    }
    #[test]
    fn busy_port() {
        for t in ["Error: listen EADDRINUSE: address already in use 127.0.0.1:5173", "Error: listen EADDRINUSE: address already in use :::5173", "Error: Port 5173 is already in use"] {
            let c = PORT_IN_USE.captures(t).unwrap();
            assert_eq!(c.get(1).or(c.get(2)).unwrap().as_str(), "5173", "{t}");
        }
    }
    #[test]
    fn cut_letter() {
        let mut b = "é".as_bytes()[..1].to_vec();
        assert_eq!(utf8(&mut b), "");
        b.push("é".as_bytes()[1]);
        assert_eq!(utf8(&mut b), "é");
    }
    #[test]
    fn stays_in_the_folder() {
        let d = std::env::temp_dir().join(format!("omnia-t{}", std::process::id()));
        std::fs::create_dir_all(d.join("sub")).unwrap();
        for f in ["index.html", ".env", "sub/a b.txt"] {
            std::fs::write(d.join(f), "x").unwrap();
        }
        let r = d.canonicalize().unwrap();
        assert!(inside(&r, "/").is_some());
        assert!(inside(&r, "/sub/a%20b.txt?x=1").is_some());
        for u in ["/.env", "/../x", "/..%2f..%2fWindows/win.start", "/%2e%2e/a", "/C:/Windows/win.start", "//server/x", "/nothing.html", "/sub"] {
            assert!(inside(&r, u).is_none(), "{u}");
        }
        std::fs::remove_dir_all(d).unwrap();
    }
}
