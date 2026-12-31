// Inicia e para o que está em "acoes". Cada comando roda dentro de um "job" do Windows,
// então parar (ou fechar o app) encerra também tudo que o comando abriu.
use crate::lista::Acao;
use crate::varre::{agora, SEM_JANELA};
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

static PORTA: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)(?:EADDRINUSE|address already in use)[^\n]*?:(\d{2,5})\b|port (\d{2,5}) is (?:already )?in use").unwrap());

struct Job(HANDLE);
unsafe impl Send for Job {}
unsafe impl Sync for Job {}
impl Job {
    fn novo(morre_junto: bool) -> Option<Job> {
        unsafe {
            let h = CreateJobObjectW(std::ptr::null(), std::ptr::null());
            if h.is_null() {
                return None;
            }
            let mut i: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = std::mem::zeroed();
            if morre_junto {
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
    pub ini: u64,
    pub fim: Option<u64>,
    pub cmd: String,
    pub programa: bool,
}
struct Proc {
    p: Pub,
    log: String,
    job: Option<Arc<Job>>,
    web: Option<Arc<tiny_http::Server>>,
}
#[derive(Serialize)]
pub struct ComLog {
    #[serde(flatten)]
    p: Pub,
    log: String,
}
pub enum Aviso {
    Proc(Pub),
    Zera(String),
    Log(String, String),
}
type Fala = Arc<dyn Fn(Aviso) + Send + Sync>;

#[derive(Clone)]
pub struct Procs {
    m: Arc<Mutex<HashMap<String, Proc>>>,
    fala: Fala,
}

/// Tira cores e controles do terminal. Guarda em `resto` uma sequência que chegou pela metade.
fn limpa(t: &str, resto: &mut String) -> String {
    let mut s = std::mem::take(resto) + t;
    if let Some(i) = s.rfind('\x1b') {
        if s.len() - i < 80 && ANSI.find_at(&s, i).is_none() {
            *resto = s.split_off(i);
        }
    }
    let s = ANSI.replace_all(&s, "").replace("\r\n", "\n").replace('\r', "\n");
    s.chars().filter(|c| *c == '\n' || *c == '\t' || *c >= ' ').collect()
}
/// Devolve o texto completo em UTF-8 e deixa em `b` os bytes de uma letra cortada ao meio.
fn utf8(b: &mut Vec<u8>) -> String {
    let corte = match std::str::from_utf8(b) {
        Err(e) if e.error_len().is_none() => e.valid_up_to(),
        _ => b.len(),
    };
    let fim = b.split_off(corte);
    String::from_utf8_lossy(&std::mem::replace(b, fim)).into_owned()
}

impl Procs {
    pub fn novo(fala: Fala) -> Self {
        Procs { m: Default::default(), fala }
    }
    pub fn todos(&self) -> Vec<ComLog> {
        self.m.lock().unwrap().values().map(|x| ComLog { p: x.p.clone(), log: x.log.clone() }).collect()
    }
    pub fn rodando(&self) -> Vec<Pub> {
        let mut v: Vec<_> = self.m.lock().unwrap().values().filter(|x| x.p.fim.is_none()).map(|x| x.p.clone()).collect();
        v.sort_by_key(|p| p.ini);
        v
    }
    pub fn url(&self, id: &str) -> Option<String> {
        self.m.lock().unwrap().get(id)?.p.url.clone()
    }
    fn log(&self, id: &str, t: &str) {
        if t.is_empty() {
            return;
        }
        let mut novo = None;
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
            if x.p.url.is_none() && !x.p.programa && x.p.fim.is_none() {
                if let Some(u) = URL.find(&x.log).filter(|u| u.end() < x.log.len()) {
                    let u = u.as_str().replace("//0.0.0.0", "//localhost").replace("//[::1]", "//localhost").replace("//[::]", "//localhost");
                    x.p.url = Some(u.trim_end_matches(['.', ',', ';']).to_string());
                    novo = Some(x.p.clone());
                }
            }
        }
        (self.fala)(Aviso::Log(id.into(), t.into()));
        if let Some(p) = novo {
            (self.fala)(Aviso::Proc(p));
        }
    }
    fn fim(&self, id: &str, cod: Option<i32>) {
        let (msg, p) = {
            let mut m = self.m.lock().unwrap();
            let Some(x) = m.get_mut(id).filter(|x| x.p.fim.is_none()) else { return };
            x.p.fim = Some(agora());
            x.p.url = None;
            x.job = None;
            x.web = None;
            let ok = cod == Some(0);
            x.p.st = if x.p.st == "parando" { "parado" } else if ok { "encerrado" } else { "erro" };
            let msg = match x.p.st {
                "parado" => "Parado por você.".into(),
                "encerrado" => "Terminou.".into(),
                _ => {
                    let porta = PORTA.captures(&x.log).map(|c| format!("A porta {} já está sendo usada por outro programa. Pare o outro e tente de novo.\n", c.get(1).or(c.get(2)).map_or("", |m| m.as_str())));
                    format!("{}Parou com erro (código {}).", porta.unwrap_or_default(), cod.map_or("desconhecido".into(), |c| c.to_string()))
                }
            };
            (msg, x.p.clone())
        };
        self.log(id, &format!("\n{msg}\n"));
        (self.fala)(Aviso::Proc(p));
    }

    pub fn iniciar(&self, k: &str, i: usize, a: &Acao, base: &Path) -> Result<(), String> {
        let id = format!("{k}#{i}");
        if self.m.lock().unwrap().get(&id).is_some_and(|x| x.p.fim.is_none()) {
            return Err("Já está rodando.".into());
        }
        let dir = a.em.as_ref().map_or(base.to_path_buf(), |e| base.join(e.replace('/', "\\")));
        if !dir.is_dir() {
            return Err(format!("Não encontrei a pasta {}", dir.display()));
        }
        if let Some(n) = a.precisa.as_ref().filter(|n| !base.join(n).exists()) {
            return Err(format!("Falta o arquivo {n}."));
        }
        let cmd = a.comando.clone().or(a.programa.clone()).or(a.pagina.clone()).unwrap_or_default();
        let programa = a.programa.is_some();
        let p = Pub { id: id.clone(), k: k.into(), i, st: "rodando", url: None, ini: agora(), fim: None, cmd: cmd.clone(), programa };
        let mut x = Proc { p: p.clone(), log: String::new(), job: None, web: None };

        if let Some(pag) = &a.pagina {
            let s = Arc::new(tiny_http::Server::http("127.0.0.1:0").map_err(|e| format!("Não consegui abrir a página: {e}"))?);
            let porta = s.server_addr().to_ip().map(|e| e.port()).unwrap_or(0);
            x.web = Some(s.clone());
            self.m.lock().unwrap().insert(id.clone(), x);
            (self.fala)(Aviso::Zera(id.clone()));
            (self.fala)(Aviso::Proc(p));
            const URLSET: &AsciiSet = &CONTROLS.add(b' ').add(b'#').add(b'?').add(b'%').add(b'"').add(b'<').add(b'>');
            self.log(&id, &format!("{}\nPronto em http://127.0.0.1:{porta}/{}\n", dir.display(), utf8_percent_encode(pag, URLSET)));
            let (eu, raiz) = (self.clone(), dir.canonicalize().map_err(|e| e.to_string())?);
            std::thread::spawn(move || {
                for q in s.incoming_requests() {
                    let raiz = raiz.clone();
                    std::thread::spawn(move || pagina(&raiz, porta, q));
                }
                eu.fim(&id, Some(0));
            });
            return Ok(());
        }

        let mut c;
        if programa {
            let arq = base.join(cmd.replace('/', "\\"));
            if !arq.is_file() {
                return Err(format!("Não encontrei {}", arq.display()));
            }
            c = Command::new(&arq);
            c.current_dir(arq.parent().unwrap_or(base)).stdout(Stdio::null()).stderr(Stdio::null());
        } else {
            c = Command::new("cmd.exe");
            c.raw_arg(format!("/d /s /c \"{cmd}\"")).current_dir(&dir).creation_flags(SEM_JANELA);
            c.stdout(Stdio::piped()).stderr(Stdio::piped());
            for (n, v) in [("BROWSER", "none"), ("NO_COLOR", "1"), ("PYTHONUTF8", "1"), ("PYTHONUNBUFFERED", "1"), ("NEXT_TELEMETRY_DISABLED", "1"), ("EXPO_NO_TELEMETRY", "1")] {
                c.env(n, v);
            }
            for n in ["PORT", "FORCE_COLOR", "NODE_OPTIONS"] {
                c.env_remove(n);
            }
        }
        // Um jogo aberto por aqui continua aberto se o app fechar; um servidor, não.
        let job = Job::novo(!programa).map(Arc::new);
        let mut f = c.stdin(Stdio::null()).spawn().map_err(|e| format!("Não consegui iniciar: {e}"))?;
        if let Some(j) = &job {
            unsafe { AssignProcessToJobObject(j.0, f.as_raw_handle() as HANDLE) };
        }
        x.job = job;
        let canos: Vec<Box<dyn Read + Send>> =
            [f.stdout.take().map(|s| Box::new(s) as _), f.stderr.take().map(|s| Box::new(s) as _)].into_iter().flatten().collect();
        self.m.lock().unwrap().insert(id.clone(), x);
        (self.fala)(Aviso::Zera(id.clone()));
        (self.fala)(Aviso::Proc(p));
        self.log(&id, &format!("{}> {cmd}\n", dir.display()));

        // Junta a saída em blocos de 40 ms, para um comando falante não travar a tela.
        let (envia, recebe) = std::sync::mpsc::channel::<String>();
        for mut cano in canos {
            let envia = envia.clone();
            std::thread::spawn(move || {
                let (mut b, mut meio, mut resto) = ([0u8; 8192], vec![], String::new());
                while let Ok(n) = cano.read(&mut b) {
                    if n == 0 {
                        break;
                    }
                    meio.extend_from_slice(&b[..n]);
                    let t = limpa(&utf8(&mut meio), &mut resto);
                    if !t.is_empty() && envia.send(t).is_err() {
                        break;
                    }
                }
            });
        }
        drop(envia);
        let (eu, id2) = (self.clone(), id.clone());
        std::thread::spawn(move || {
            while let Ok(mut t) = recebe.recv() {
                std::thread::sleep(Duration::from_millis(40));
                while let Ok(x) = recebe.try_recv() {
                    t.push_str(&x);
                }
                eu.log(&id2, &t);
            }
        });
        let eu = self.clone();
        std::thread::spawn(move || {
            let cod = f.wait().ok().and_then(|s| s.code());
            std::thread::sleep(Duration::from_millis(120));
            eu.fim(&id, cod);
        });
        Ok(())
    }
    pub fn parar(&self, id: &str) -> Result<(), String> {
        let (p, job, web) = {
            let mut m = self.m.lock().unwrap();
            let x = m.get_mut(id).filter(|x| x.p.st == "rodando").ok_or("Não está rodando.")?;
            x.p.st = "parando";
            (x.p.clone(), x.job.clone(), x.web.clone())
        };
        (self.fala)(Aviso::Proc(p));
        if let Some(j) = job {
            unsafe { TerminateJobObject(j.0, 1) };
        }
        if let Some(w) = web {
            w.unblock();
        }
        Ok(())
    }
}

fn tipo(p: &Path) -> &'static str {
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
/// Caminho dentro da pasta do projeto, ou nada se tentar sair dela ou abrir arquivo oculto.
fn dentro(raiz: &Path, url: &str) -> Option<PathBuf> {
    let u = percent_decode_str(url.split(['?', '#']).next()?).decode_utf8().ok()?.into_owned();
    if u.split(['/', '\\']).any(|s| s.starts_with('.')) || u.contains(':') {
        return None;
    }
    let mut p = raiz.join(u.trim_start_matches(['/', '\\']));
    if p.is_dir() {
        p = p.join("index.html");
    }
    p.canonicalize().ok().filter(|c| c.starts_with(raiz) && c.is_file())
}
fn pagina(raiz: &Path, porta: u16, q: tiny_http::Request) {
    use tiny_http::{Header, Method, Response, StatusCode};
    let h = |a: &str, b: &str| Header::from_bytes(a, b).unwrap();
    let pega = |n: &'static str| q.headers().iter().find(|x| x.field.equiv(n)).map(|x| x.value.as_str().to_string());
    // Só responde a este endereço: um site de fora não consegue ler a pasta usando outro nome.
    let host = pega("Host").unwrap_or_default();
    if host != format!("127.0.0.1:{porta}") && host != format!("localhost:{porta}") {
        let _ = q.respond(Response::empty(403));
        return;
    }
    if !matches!(q.method(), Method::Get | Method::Head) {
        let _ = q.respond(Response::empty(405));
        return;
    }
    let Some((p, mut f)) = dentro(raiz, q.url()).and_then(|p| std::fs::File::open(&p).ok().map(|f| (p, f))) else {
        let _ = q.respond(Response::from_string("Não encontrado").with_status_code(404));
        return;
    };
    let tam = f.metadata().map(|m| m.len()).unwrap_or(0);
    let mut hs = vec![h("Content-Type", tipo(&p)), h("Cache-Control", "no-store"), h("Accept-Ranges", "bytes")];
    // Vídeo e áudio pedem pedaços do arquivo.
    let faixa = pega("Range").and_then(|r| {
        let (a, b) = r.strip_prefix("bytes=")?.split_once('-')?;
        let (a, b) = if a.is_empty() { (tam.saturating_sub(b.parse().ok()?), tam.saturating_sub(1)) } else { (a.parse().ok()?, b.parse().unwrap_or(u64::MAX).min(tam.saturating_sub(1))) };
        (a <= b && a < tam).then_some((a, b))
    });
    let (st, n) = match faixa {
        Some((a, b)) => {
            let _ = std::io::Seek::seek(&mut f, std::io::SeekFrom::Start(a));
            hs.push(h("Content-Range", &format!("bytes {a}-{b}/{tam}")));
            (206, b - a + 1)
        }
        None => (200, tam),
    };
    let _ = q.respond(Response::new(StatusCode(st), hs, f.take(n), Some(n as usize), None));
}

#[cfg(test)]
mod testes {
    use super::*;
    #[test]
    fn limpa_cores_cortadas() {
        let mut r = String::new();
        assert_eq!(limpa("oi \x1b[3", &mut r), "oi ");
        assert_eq!(limpa("2mverde\x1b[0m\r\nfim", &mut r), "verde\nfim");
        assert!(r.is_empty());
    }
    #[test]
    fn porta_ocupada() {
        for t in ["Error: listen EADDRINUSE: address already in use 127.0.0.1:5173", "Error: listen EADDRINUSE: address already in use :::5173", "Error: Port 5173 is already in use"] {
            let c = PORTA.captures(t).unwrap();
            assert_eq!(c.get(1).or(c.get(2)).unwrap().as_str(), "5173", "{t}");
        }
    }
    #[test]
    fn letra_cortada() {
        let mut b = "é".as_bytes()[..1].to_vec();
        assert_eq!(utf8(&mut b), "");
        b.push("é".as_bytes()[1]);
        assert_eq!(utf8(&mut b), "é");
    }
    #[test]
    fn nao_sai_da_pasta() {
        let d = std::env::temp_dir().join(format!("omnia-t{}", std::process::id()));
        std::fs::create_dir_all(d.join("sub")).unwrap();
        for f in ["index.html", ".env", "sub/a b.txt"] {
            std::fs::write(d.join(f), "x").unwrap();
        }
        let r = d.canonicalize().unwrap();
        assert!(dentro(&r, "/").is_some());
        assert!(dentro(&r, "/sub/a%20b.txt?x=1").is_some());
        for u in ["/.env", "/../x", "/..%2f..%2fWindows/win.ini", "/%2e%2e/a", "/C:/Windows/win.ini", "//servidor/x", "/nada.html", "/sub"] {
            assert!(dentro(&r, u).is_none(), "{u}");
        }
        std::fs::remove_dir_all(d).unwrap();
    }
}
