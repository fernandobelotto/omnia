// Omnia: all your projects in one place. When the window closes, the web view is shut down and only this process stays in the tray.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#[macro_use]
mod lang;
mod list;
mod procs;
mod scan;
mod trash;

use list::{List, Repo, View};
use notify::Watcher;
use procs::{Notice, Procs};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet, VecDeque};
use std::fs;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc, Mutex, OnceLock,
};
use std::time::Duration;
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem, Submenu};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager, RunEvent, State, WebviewUrl, WebviewWindowBuilder};
use tauri_plugin_autostart::ManagerExt;
use scan::{now, Scan};

/// Shown on the taskbar and the tray, so that it is clear which version is open.
const NAME: &str = concat!("Omnia v", env!("CARGO_PKG_VERSION"));
const SIX_HOURS: u64 = 6 * 3_600_000;

#[derive(Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
struct Config {
    /// "en" or "pt".
    lang: String,
    #[serde(alias = "bandeja")]
    tray: bool,
    x: Option<i32>,
    y: Option<i32>,
    #[serde(alias = "larg")]
    width: f64,
    #[serde(alias = "alt")]
    height: f64,
    #[serde(alias = "cheia")]
    maximized: bool,
}
impl Default for Config {
    fn default() -> Self {
        Config { lang: "en".into(), tray: true, x: None, y: None, width: 1320.0, height: 860.0, maximized: false }
    }
}
#[derive(Clone, Serialize, Default)]
struct SyncState {
    reading: bool,
    done: usize,
    total: usize,
    at: u64,
    error: Option<String>,
    warnings: Vec<String>,
}
#[derive(Default)]
struct Data {
    list: List,
    scans: HashMap<String, Scan>,
    repos: HashMap<String, Repo>,
    names: serde_json::Map<String, Value>,
    marked: Vec<String>,
    starred: Vec<String>,
    queue: VecDeque<String>,
    queued: HashSet<String>,
    sync: SyncState,
    git_at: HashMap<String, u64>,
}
struct App {
    dir: PathBuf,
    default_root: PathBuf,
    root: Mutex<PathBuf>,
    d: Mutex<Data>,
    cfg: Mutex<Config>,
    procs: Procs,
    quitting: AtomicBool,
    h: OnceLock<AppHandle>,
}
type Ap = Arc<App>;

fn read_json<T: serde::de::DeserializeOwned>(p: &Path) -> Option<T> {
    serde_json::from_str(fs::read_to_string(p).ok()?.trim_start_matches('\u{feff}')).ok()
}
/// Writes to a file next to it and swaps them, so that a half-written file is never left behind.
fn save(p: &Path, v: &impl Serialize, pretty: bool) -> Result<(), String> {
    let s = if pretty { serde_json::to_string_pretty(v) } else { serde_json::to_string(v) }.map_err(|e| e.to_string())?;
    static ONE: Mutex<()> = Mutex::new(());
    let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
    let t = p.with_extension("json.new");
    fs::write(&t, s).and_then(|_| fs::rename(&t, p)).map_err(|e| tr!("Could not save {}: {e}", "Não consegui salvar {}: {e}", p.display()))
}

/// Omnia 1.0 used Portuguese file names. If the old one is there and the new one is not, keep using it.
fn pick(dir: &Path, new: &str, old: &str) -> PathBuf {
    let (n, o) = (dir.join(new), dir.join(old));
    if !n.exists() && o.exists() { o } else { n }
}
fn list_file(dir: &Path) -> PathBuf {
    pick(dir, "projects.json", "projetos.json")
}
fn media_dir(dir: &Path) -> PathBuf {
    pick(dir, "media", "midia")
}
/// The help in the current language. Written when it is first needed.
fn help_file(dir: &Path) -> PathBuf {
    let (name, text) = if lang::pt() {
        ("LEIA-ME.md", include_str!("../docs/HOW-TO-EDIT.pt-BR.md"))
    } else {
        ("HOW-TO-EDIT.md", include_str!("../docs/HOW-TO-EDIT.md"))
    };
    let p = dir.join(name);
    if !p.exists() {
        let _ = fs::write(&p, text);
    }
    p
}

impl App {
    fn emit<T: Serialize + Clone>(&self, ev: &str, v: T) {
        if let Some(h) = self.h.get() {
            let _ = h.emit(ev, v);
        }
    }
    fn root(&self) -> PathBuf {
        self.root.lock().unwrap().clone()
    }
    fn views(&self, d: &Data) -> Vec<View> {
        let root = self.root();
        d.list.iter().map(|(k, e)| list::build_view(k, e, d.scans.get(k), &d.repos, &root, d.queued.contains(k))).collect()
    }
    fn emit_one(&self, k: &str) {
        let t = {
            let d = self.d.lock().unwrap();
            d.list.get(k).map(|e| list::build_view(k, e, d.scans.get(k), &d.repos, &self.root(), d.queued.contains(k)))
        };
        if let Some(t) = t {
            self.emit("project", t);
        }
    }
    fn emit_sync(&self) {
        let s = self.d.lock().unwrap().sync.clone();
        self.emit("sync", s);
    }

    /// Reads the list again. With an error, the screen keeps showing the last good version.
    fn reload(&self, force: bool) {
        let text = fs::read_to_string(list_file(&self.dir)).map_err(|_| tr!("The file projects.json was not found.", "Não encontrei o arquivo projects.json."));
        let r = text.as_ref().map_err(String::clone).and_then(|s| list::parse_list(s));
        let mut root_changed = false;
        if let (Ok(_), Ok(t)) = (&r, &text) {
            let new = list::root_of(t).unwrap_or_else(|| self.default_root.clone());
            let mut current = self.root.lock().unwrap();
            root_changed = *current != new;
            *current = new;
        }
        if root_changed {
            self.emit("root", self.root());
        }
        let views = {
            let mut d = self.d.lock().unwrap();
            match r {
                Err(e) => {
                    d.sync.error = Some(e);
                    None
                }
                Ok((l, warns)) => {
                    let changed = force || root_changed || l != d.list || d.sync.error.is_some();
                    d.sync.error = None;
                    d.sync.warnings = warns;
                    d.list = l;
                    changed.then(|| {
                        let fresh: Vec<String> = d.list.iter()
                            .filter(|(k, e)| e.folder.is_some() && !self.unreadable(e) && d.scans.get(*k).is_none_or(|l| l.sig != e.sig()))
                            .map(|(k, _)| k.clone()).collect();
                        self.enqueue(&mut d, fresh);
                        self.views(&d)
                    })
                }
            }
        };
        if let Some(t) = views {
            self.emit("projects", t);
        }
        self.emit_sync();
    }
    /// WSL folders are not read: that would start Linux on every refresh.
    fn unreadable(&self, e: &list::Entry) -> bool {
        e.path(&self.root()).is_some_and(|p| scan::is_wsl(&p))
    }
    fn enqueue(&self, d: &mut Data, ks: Vec<String>) {
        for k in ks {
            if d.queued.insert(k.clone()) {
                d.queue.push_back(k);
                d.sync.total += 1;
            }
        }
        d.sync.reading = !d.queued.is_empty();
    }
    fn refresh_all(self: &Arc<Self>) {
        {
            let mut d = self.d.lock().unwrap();
            let ks = d.list.iter().filter(|(_, e)| e.folder.is_some() && !self.unreadable(e)).map(|(k, _)| k.clone()).collect();
            self.enqueue(&mut d, ks);
        }
        self.emit_sync();
        let me = self.clone();
        std::thread::spawn(move || me.github());
    }
    fn github(&self) {
        let owners: HashSet<String> = {
            let d = self.d.lock().unwrap();
            d.list.values().filter_map(|e| e.github.as_ref()?.split('/').next().map(str::to_lowercase)).collect()
        };
        let mut rs: Vec<Repo> = vec![];
        for o in owners {
            let mut c = Command::new("gh");
            c.args(["repo", "list", &o, "--limit", "500", "--json", "nameWithOwner,isPrivate,isFork,isArchived,pushedAt,primaryLanguage,diskUsage"]);
            // No internet or not signed in: keep the data from the last time.
            let Some(v) = scan::run(&mut c, Duration::from_secs(40)).and_then(|s| serde_json::from_str::<Vec<Repo>>(&s).ok()) else { return };
            rs.extend(v);
        }
        if rs.is_empty() {
            return;
        }
        let _ = save(&self.dir.join("github.json"), &json!({"at": now(), "rs": rs}), false);
        let t = {
            let mut d = self.d.lock().unwrap();
            d.repos = rs.into_iter().map(|r| (r.nameWithOwner.to_lowercase(), r)).collect();
            self.views(&d)
        };
        self.emit("projects", t);
    }
    fn worker(self: Arc<Self>) {
        use windows_sys::Win32::System::Threading::*;
        // Background priority: does not compete for disk or CPU with what you are using.
        unsafe { SetThreadPriority(GetCurrentThread(), THREAD_MODE_BACKGROUND_BEGIN) };
        loop {
            let q = {
                let mut d = self.d.lock().unwrap();
                d.queue.pop_front().map(|k| {
                    let q = d.list.get(&k).and_then(|e| {
                        let folder = e.path(&self.root())?;
                        Some(scan::Request {
                            id: list::id_of(&k), sig: e.sig(), icon: e.icon.clone(), images: e.images.clone(),
                            video: e.video.clone(), measure: !e.skip_size, folder,
                        })
                    });
                    (q, d.scans.get(&k).cloned(), k)
                })
            };
            let Some((q, before, k)) = q else {
                std::thread::sleep(Duration::from_millis(150));
                continue;
            };
            let l = q.filter(|q| q.folder.is_dir())
                .and_then(|q| {
                    let f = std::panic::AssertUnwindSafe(|| scan::project(&q, &media_dir(&self.dir), before.as_ref()));
                    std::panic::catch_unwind(f).ok()
                });
            let finished = {
                let mut d = self.d.lock().unwrap();
                if let Some(l) = l {
                    d.scans.insert(k.clone(), l);
                }
                d.queued.remove(&k);
                d.sync.done += 1;
                let end = d.queued.is_empty();
                if end {
                    let big = d.sync.total >= 50;
                    (d.sync.reading, d.sync.done, d.sync.total) = (false, 0, 0);
                    if big {
                        d.sync.at = now();
                    }
                }
                end.then(|| self.cache(&d))
            };
            if let Some(c) = finished {
                let _ = save(&self.dir.join("cache.json"), &c, false);
            }
            self.emit_one(&k);
            self.emit_sync();
        }
    }
    fn cache(&self, d: &Data) -> Value {
        json!({"at": d.sync.at, "scans": d.list.keys().filter_map(|k| Some((k.clone(), serde_json::to_value(d.scans.get(k)?).ok()?))).collect::<serde_json::Map<_, _>>()})
    }
    /// Checks only the Git of the open project, without reading the whole folder again.
    fn check_git(self: &Arc<Self>, k: &str) {
        let p = {
            let mut d = self.d.lock().unwrap();
            if d.git_at.get(k).is_some_and(|t| now() - t < 20_000) || d.queued.contains(k) {
                return;
            }
            d.git_at.insert(k.into(), now());
            d.list.get(k).filter(|e| !self.unreadable(e)).and_then(|e| e.path(&self.root()))
        };
        let (Some(p), me, k) = (p, self.clone(), k.to_string()) else { return };
        std::thread::spawn(move || {
            let g = scan::git_info(&p);
            let changed = {
                let mut d = me.d.lock().unwrap();
                match d.scans.get_mut(&k) {
                    Some(l) if l.git != g => {
                        l.git = g;
                        true
                    }
                    _ => false,
                }
            };
            if changed {
                me.emit_one(&k);
                me.emit("detail", &k);
            }
        });
    }
    fn read_choices(&self) {
        let names: Option<serde_json::Map<String, Value>> = read_json(&pick(&self.dir, "names.json", "nomes.json"));
        let marks: Option<Vec<String>> = read_json(&pick(&self.dir, "remove.json", "remover.json"));
        let stars: Option<Vec<String>> = read_json(&self.dir.join("favorites.json"));
        let (a, b, c) = {
            let mut d = self.d.lock().unwrap();
            (names.filter(|n| *n != d.names).inspect(|n| d.names = n.clone()), marks.filter(|m| *m != d.marked).inspect(|m| d.marked = m.clone()),
                stars.filter(|s| *s != d.starred).inspect(|s| d.starred = s.clone()))
        };
        if let Some(n) = a {
            self.emit("names", n);
        }
        if let Some(m) = b {
            self.emit("marked", m);
        }
        if let Some(s) = c {
            self.emit("starred", s);
        }
    }
    fn watch(self: Arc<Self>) {
        let (tx, rx) = std::sync::mpsc::channel();
        let Ok(mut w) = notify::recommended_watcher(move |e: notify::Result<notify::Event>| {
            for p in e.map(|e| e.paths).unwrap_or_default() {
                if let Some(n) = p.file_name() {
                    let _ = tx.send(n.to_string_lossy().to_lowercase());
                }
            }
        }) else { return };
        if w.watch(&self.dir, notify::RecursiveMode::NonRecursive).is_err() {
            return;
        }
        while let Ok(n) = rx.recv() {
            let mut ns = HashSet::from([n]);
            // Wait for the editor to finish saving.
            while let Ok(n) = rx.recv_timeout(Duration::from_millis(180)) {
                ns.insert(n);
            }
            if ns.contains("projects.json") || ns.contains("projetos.json") {
                self.reload(false);
            }
            if ["names.json", "nomes.json", "remove.json", "remover.json", "favorites.json"].iter().any(|n| ns.contains(*n)) {
                self.read_choices();
            }
        }
    }
    fn save_cfg(&self, f: impl FnOnce(&mut Config)) -> Result<(), String> {
        let c = {
            let mut c = self.cfg.lock().unwrap();
            f(&mut c);
            c.clone()
        };
        save(&self.dir.join("config.json"), &c, true)
    }
}

/// Held while names, marks and favorites change, so that the file always ends up with the latest ones.
static CHOICES: Mutex<()> = Mutex::new(());

/* ---------- requests from the screen ---------- */
type Res<T = ()> = Result<T, String>;

#[tauri::command(async)]
fn state(a: State<Ap>) -> Value {
    let d = a.d.lock().unwrap();
    json!({"projects": a.views(&d), "procs": a.procs.all(), "names": d.names, "marked": d.marked, "starred": d.starred, "sync": d.sync,
        "root": a.root(), "version": env!("CARGO_PKG_VERSION"),
        "lang": a.cfg.lock().unwrap().lang, "file": list_file(&a.dir).file_name().map(|n| n.to_string_lossy().into_owned())})
}
#[tauri::command(async)]
fn detail(a: State<Ap>, k: String, check: bool) -> Value {
    if check {
        a.check_git(&k);
    }
    let d = a.d.lock().unwrap();
    d.scans.get(&k).map(|l| json!({"tree": l.tree, "readme": l.readme, "log": l.git.as_ref().map(|g| &g.log)})).unwrap_or(Value::Null)
}
#[tauri::command(async)]
fn start(a: State<Ap>, k: String, i: usize) -> Res {
    let (action, p) = {
        let d = a.d.lock().unwrap();
        let e = d.list.get(&k).ok_or_else(|| tr!("Unknown project.", "Projeto desconhecido."))?;
        (e.actions.get(i).cloned().ok_or_else(|| tr!("Unknown action.", "Ação desconhecida."))?, e.path(&a.root()).ok_or_else(|| tr!("This project is not on this PC.", "Este projeto não está no PC."))?)
    };
    a.procs.start(&k, i, &action, &p)
}
#[tauri::command(async)]
fn stop(a: State<Ap>, id: String) -> Res {
    a.procs.stop(&id)
}
fn open_url(u: &str) -> Res {
    if !(u.starts_with("http://") || u.starts_with("https://")) {
        return Err(tr!("Address refused.", "Endereço recusado."));
    }
    Command::new("rundll32.exe").args(["url.dll,FileProtocolHandler", u]).spawn().map(|_| ()).map_err(|e| e.to_string())
}
/// The screen only says which project; the address always comes from the list or from the process.
#[tauri::command(async)]
fn open(a: State<Ap>, k: Option<String>, id: Option<String>, what: Option<String>) -> Res {
    if let Some(id) = id {
        return open_url(&a.procs.url(&id).ok_or_else(|| tr!("There is no address yet.", "Ainda não tem endereço."))?);
    }
    let p = match what.as_deref() {
        Some("list") => list_file(&a.dir),
        Some("help") => help_file(&a.dir),
        Some("github") => {
            let u = k.and_then(|k| a.d.lock().unwrap().scans.get(&k)?.git.as_ref()?.github_page());
            return open_url(&u.ok_or_else(|| tr!("No address.", "Sem endereço."))?);
        }
        _ => {
            let (p, g) = {
                let d = a.d.lock().unwrap();
                let e = k.as_ref().and_then(|k| d.list.get(k)).ok_or_else(|| tr!("Unknown project.", "Projeto desconhecido."))?;
                (e.path(&a.root()), e.github.clone())
            };
            match (p, g) {
                (Some(p), _) => p,
                (_, Some(g)) => return open_url(&format!("https://github.com/{g}")),
                _ => return Err(tr!("No address.", "Sem endereço.")),
            }
        }
    };
    if !scan::is_wsl(&p) && !p.exists() {
        return Err(tr!("Not found: {}", "Não encontrei {}", p.display()));
    }
    Command::new("explorer.exe").raw_arg(format!("\"{}\"", p.display())).spawn().map(|_| ()).map_err(|e| e.to_string())
}
#[tauri::command(async)]
fn name(a: State<Ap>, k: String, name: String) -> Res {
    let _held = CHOICES.lock().unwrap_or_else(|e| e.into_inner());
    let n: String = name.trim().chars().take(100).collect();
    let m = {
        let mut d = a.d.lock().unwrap();
        if !d.list.contains_key(&k) {
            return Err(tr!("Unknown project.", "Projeto desconhecido."));
        }
        if n.is_empty() {
            d.names.shift_remove(&k);
        } else {
            d.names.insert(k, n.into());
        }
        d.names.clone()
    };
    save(&pick(&a.dir, "names.json", "nomes.json"), &m, true)?;
    a.emit("names", m);
    Ok(())
}
/// Puts a project in one of the saved lists of choices, or takes it out.
fn choose(a: &App, k: String, on: bool, of: fn(&mut Data) -> &mut Vec<String>, file: &Path, ev: &str) -> Res {
    let _held = CHOICES.lock().unwrap_or_else(|e| e.into_inner());
    let m = {
        let mut d = a.d.lock().unwrap();
        if !d.list.contains_key(&k) {
            return Err(tr!("Unknown project.", "Projeto desconhecido."));
        }
        let l = of(&mut d);
        l.retain(|x| *x != k);
        if on {
            l.push(k);
        }
        l.clone()
    };
    save(file, &m, true)?;
    a.emit(ev, m);
    Ok(())
}
/// Only stores the mark. Nothing moves until `trash` is asked for.
#[tauri::command(async)]
fn mark(a: State<Ap>, k: String, on: bool) -> Res {
    choose(&a, k, on, |d| &mut d.marked, &pick(&a.dir, "remove.json", "remover.json"), "marked")
}
#[tauri::command(async)]
fn star(a: State<Ap>, k: String, on: bool) -> Res {
    choose(&a, k, on, |d| &mut d.starred, &a.dir.join("favorites.json"), "starred")
}
/// Whether `x` is the folder `real` or is somewhere inside it. `real` is already canonical.
fn holds(real: &Path, x: &Path) -> bool {
    x.canonicalize().is_ok_and(|x| x.starts_with(real))
}
/// Says why a project cannot go to the Recycle Bin, or gives its folder.
fn can_trash(a: &App, k: &str) -> Res<PathBuf> {
    use windows_sys::Win32::Storage::FileSystem::GetDriveTypeW;
    const FIXED: u32 = 3;
    let root = a.root();
    let (p, others, reading) = {
        let d = a.d.lock().unwrap();
        let e = d.list.get(k).ok_or_else(|| tr!("Unknown project.", "Projeto desconhecido."))?;
        let p = e.path(&root).ok_or_else(|| tr!("It is only on GitHub. There is no folder on this PC.", "Está só no GitHub. Não há pasta neste PC."))?;
        let others: Vec<_> = d.list.iter().filter(|(o, _)| *o != k).filter_map(|(_, e)| Some((e.name.clone(), e.path(&root)?))).collect();
        (p, others, d.queued.contains(k))
    };
    let disk: Vec<u16> = p.to_string_lossy().chars().take(3).chain(['\0']).collect::<String>().encode_utf16().collect();
    if p.to_string_lossy().as_bytes().get(1) != Some(&b':') || unsafe { GetDriveTypeW(disk.as_ptr()) } != FIXED {
        return Err(tr!("This disk has no Recycle Bin.", "Este disco não tem Lixeira."));
    }
    if !p.is_dir() {
        return Err(tr!("Folder not found: {}", "Não encontrei a pasta {}", p.display()));
    }
    if reading {
        return Err(tr!("Omnia is still reading this folder. Try again when it finishes.", "O Omnia ainda está lendo esta pasta. Tente de novo quando terminar."));
    }
    if a.procs.running().iter().any(|x| x.k == k) {
        return Err(tr!("It is running. Stop it first.", "Está rodando. Pare antes."));
    }
    let real = p.canonicalize().map_err(|e| e.to_string())?;
    let vital = [Some(a.dir.clone()), Some(root), std::env::current_exe().ok(), std::env::var_os("USERPROFILE").map(PathBuf::from), std::env::var_os("SystemRoot").map(PathBuf::from)];
    if real.parent().is_none() || vital.iter().flatten().any(|x| holds(&real, x)) {
        return Err(tr!("This folder holds more than the project.", "Esta pasta tem mais do que o projeto."));
    }
    if let Some((n, _)) = others.iter().find(|(_, x)| !scan::is_wsl(x) && holds(&real, x)) {
        return Err(tr!("Another project is inside it: {n}. Mark that one too, or move it out.", "Tem outro projeto dentro dela: {n}. Marque esse também ou tire de lá."));
    }
    Ok(p)
}
/// Takes projects out of the list and keeps their entries in `removed.json`. Folders are not touched.
fn leave_list(a: &App, ks: &[String], broken: String) -> Res {
    let file = list_file(&a.dir);
    // Always reads the file again: it may have been edited in the meantime.
    let (text, taken) = list::without(&fs::read_to_string(&file).map_err(|e| e.to_string())?, ks).ok_or(broken)?;
    let kept = a.dir.join("removed.json");
    let mut all: serde_json::Map<String, Value> = read_json(&kept).unwrap_or_default();
    all.extend(taken);
    save(&kept, &all, true)?;
    let t = file.with_extension("json.new");
    fs::write(&t, text).and_then(|_| fs::rename(&t, &file)).map_err(|e| tr!("Could not save {}: {e}", "Não consegui salvar {}: {e}", file.display()))?;
    let _held = CHOICES.lock().unwrap_or_else(|e| e.into_inner());
    let (m, n, s) = {
        let mut d = a.d.lock().unwrap();
        let before = d.starred.len();
        d.starred.retain(|x| !ks.contains(x));
        d.marked.retain(|x| !ks.contains(x));
        d.names.retain(|x, _| !ks.contains(x));
        (d.marked.clone(), d.names.clone(), (d.starred.len() != before).then(|| d.starred.clone()))
    };
    save(&pick(&a.dir, "remove.json", "remover.json"), &m, true)?;
    save(&pick(&a.dir, "names.json", "nomes.json"), &n, true)?;
    if let Some(s) = &s {
        save(&a.dir.join("favorites.json"), s, true)?;
    }
    a.reload(false);
    a.emit("marked", m);
    a.emit("names", n);
    if let Some(s) = s {
        a.emit("starred", s);
    }
    Ok(())
}
/// For projects whose folder is gone. No file is deleted.
#[tauri::command(async)]
fn unlist(a: State<Ap>, ks: Vec<String>) -> Res {
    let root = a.root();
    for k in &ks {
        let p = a.d.lock().unwrap().list.get(k).ok_or_else(|| tr!("Unknown project.", "Projeto desconhecido."))?.path(&root);
        if p.is_none_or(|p| scan::is_wsl(&p) || p.exists()) {
            return Err(tr!("The folder of {k} exists. Nothing was changed.", "A pasta de {k} existe. Nada foi alterado."));
        }
    }
    leave_list(&a, &ks, tr!("The list has an error. Fix it first.", "A lista está com erro. Corrija antes."))
}
/// Moves folders to the Recycle Bin and takes those projects out of the list.
#[tauri::command(async)]
fn trash(a: State<Ap>, ks: Vec<String>) -> Res<Value> {
    let file = list_file(&a.dir);
    let read = || fs::read_to_string(&file).map_err(|e| e.to_string());
    let broken = || tr!("The list has an error. Fix it first.", "A lista está com erro. Corrija antes.");
    list::without(&read()?, &ks).ok_or_else(broken)?;
    // The innermost folders go first, so that a project inside another one gets its own place in the bin.
    let mut order: Vec<(usize, String)> = {
        let (d, root) = (a.d.lock().unwrap(), a.root());
        ks.into_iter().map(|k| (d.list.get(&k).and_then(|e| e.path(&root)).map_or(0, |p| p.components().count()), k)).collect()
    };
    order.sort_by(|x, y| y.0.cmp(&x.0));
    let (mut moved, mut failed) = (vec![], vec![]);
    for (_, k) in order {
        match can_trash(&a, &k).and_then(|p| trash::recycle(&p)) {
            Ok(()) => moved.push(k),
            Err(e) => failed.push(json!({"k": k, "error": e})),
        }
    }
    if !moved.is_empty() {
        leave_list(&a, &moved, tr!("The folders are in the Recycle Bin, but the list has an error and was not changed.", "As pastas estão na Lixeira, mas a lista está com erro e não foi alterada."))?;
    }
    Ok(json!({"moved": moved, "failed": failed}))
}
/// Size and free space of the disks that hold projects.
#[tauri::command(async)]
fn disks(a: State<Ap>) -> Vec<Value> {
    use windows_sys::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;
    let ls: std::collections::BTreeSet<char> = {
        let d = a.d.lock().unwrap();
        d.list.values().filter_map(|e| {
            let p = e.path(&a.root())?.to_string_lossy().into_owned();
            (p.as_bytes().get(1) == Some(&b':')).then(|| p.chars().next().unwrap_or('C').to_ascii_uppercase())
        }).collect()
    };
    ls.into_iter().filter_map(|l| {
        let r: Vec<u16> = format!("{l}:\\\0").encode_utf16().collect();
        let (mut free, mut total) = (0u64, 0u64);
        let ok = unsafe { GetDiskFreeSpaceExW(r.as_ptr(), &mut free, &mut total, std::ptr::null_mut()) } != 0;
        ok.then(|| json!({"d": format!("{l}:"), "free": free, "total": total}))
    }).collect()
}
#[tauri::command(async)]
fn refresh(a: State<Ap>) {
    a.refresh_all();
}
#[tauri::command(async)]
fn settings(h: AppHandle, a: State<Ap>, tray: Option<bool>, windows: Option<bool>, lang: Option<String>) -> Res<Value> {
    if let Some(l) = lang.filter(|l| l == "en" || l == "pt") {
        lang::set(l == "pt");
        a.save_cfg(|c| c.lang = l)?;
        a.reload(true);
        update_tray(&h);
    }
    if let Some(b) = tray {
        a.save_cfg(|c| c.tray = b)?;
    }
    let al = h.autolaunch();
    if let Some(w) = windows {
        if w { al.enable() } else { al.disable() }.map_err(|e| e.to_string())?;
    }
    let (b, l) = {
        let c = a.cfg.lock().unwrap();
        (c.tray, c.lang.clone())
    };
    Ok(json!({"lang": l, "tray": b, "windows": al.is_enabled().unwrap_or(false)}))
}
#[tauri::command(async)]
fn quit(h: AppHandle, a: State<Ap>) {
    a.quitting.store(true, Ordering::SeqCst);
    h.exit(0);
}

/* ---------- window and tray ---------- */
fn show(h: &AppHandle) {
    if let Some(w) = h.get_webview_window("main") {
        let _ = w.unminimize();
        let _ = w.show();
        let _ = w.set_focus();
        return;
    }
    let h = h.clone();
    // Creating the window outside the event loop avoids a deadlock on Windows.
    std::thread::spawn(move || {
        let a = h.state::<Ap>().inner().clone();
        let c = a.cfg.lock().unwrap().clone();
        let test = std::env::var_os("OMNIA_TEST").is_some();
        let mut b = WebviewWindowBuilder::new(&h, "main", WebviewUrl::default())
            .title(NAME)
            .inner_size(c.width.max(640.0), c.height.max(480.0))
            .min_inner_size(640.0, 480.0)
            .decorations(false)
            .shadow(true)
            .visible(false)
            .data_directory(if a.dir.join("app").is_dir() { pick(&a.dir.join("app"), "webview", "tela") } else { pick(&a.dir, "webview", "tela") })
            .on_navigation(|u| u.host_str() == Some("tauri.localhost") || u.scheme() == "tauri");
        if test {
            let port = std::env::var("OMNIA_TEST").unwrap_or_default();
            b = b.position(-9000.0, 0.0).skip_taskbar(true).focused(false)
                .additional_browser_args(&format!("--remote-debugging-port={port} --disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection,CalculateNativeWinOcclusion"));
        }
        let Ok(w) = b.build() else { return };
        if !test {
            // Go back to where it was, if that monitor still exists.
            let valid = |x: i32, y: i32| w.available_monitors().unwrap_or_default().iter().any(|m| {
                let (p, s) = (m.position(), m.size());
                x + 80 >= p.x && y >= p.y - 8 && x + 80 < p.x + s.width as i32 && y + 40 < p.y + s.height as i32
            });
            match (c.x, c.y) {
                (Some(x), Some(y)) if valid(x, y) => {
                    let _ = w.set_position(tauri::PhysicalPosition::new(x, y));
                }
                _ => {
                    let _ = w.center();
                }
            }
            if c.maximized {
                let _ = w.maximize();
            }
        }
        let _ = w.show();
        if !test {
            let _ = w.set_focus();
        }
    });
}
fn save_window(a: &App, w: &tauri::Window) {
    if std::env::var_os("OMNIA_TEST").is_some() || w.is_minimized().unwrap_or(false) {
        return;
    }
    let maximized = w.is_maximized().unwrap_or(false);
    let (p, s, f) = (w.outer_position().ok(), w.inner_size().ok(), w.scale_factor().unwrap_or(1.0));
    let _ = a.save_cfg(|c| {
        c.maximized = maximized;
        if let (false, Some(p), Some(s)) = (maximized, p, s) {
            (c.x, c.y) = (Some(p.x), Some(p.y));
            (c.width, c.height) = (s.width as f64 / f, s.height as f64 / f);
        }
    });
}
fn menu(h: &AppHandle, a: &App) -> tauri::Result<Menu<tauri::Wry>> {
    let m = Menu::with_items(h, &[&MenuItem::with_id(h, "open", tr!("Open Omnia", "Abrir o Omnia"), true, None::<&str>)?])?;
    let r = a.procs.running();
    if !r.is_empty() {
        m.append(&PredefinedMenuItem::separator(h)?)?;
        let d = a.d.lock().unwrap();
        for p in r {
            let n = d.list.get(&p.k).map_or(p.k.clone(), |e| e.name.clone());
            let s = Submenu::new(h, n, true)?;
            if p.url.is_some() {
                s.append(&MenuItem::with_id(h, format!("url:{}", p.id), tr!("Open in browser", "Abrir no navegador"), true, None::<&str>)?)?;
            }
            s.append(&MenuItem::with_id(h, format!("stop:{}", p.id), tr!("Stop", "Parar"), true, None::<&str>)?)?;
            m.append(&s)?;
        }
    }
    m.append(&PredefinedMenuItem::separator(h)?)?;
    m.append(&MenuItem::with_id(h, "quit", tr!("Quit and stop everything", "Sair e parar tudo"), true, None::<&str>)?)?;
    Ok(m)
}
fn update_tray(h: &AppHandle) {
    let h2 = h.clone();
    let _ = h.run_on_main_thread(move || {
        let a = h2.state::<Ap>().inner().clone();
        if let (Some(t), Ok(m)) = (h2.tray_by_id("tray"), menu(&h2, &a)) {
            let n = a.procs.running().len();
            let _ = t.set_menu(Some(m));
            let _ = t.set_tooltip(Some(match n { 0 => NAME.into(), 1 => tr!("{NAME}: 1 project running", "{NAME}: 1 projeto rodando"), n => tr!("{NAME}: {n} projects running", "{NAME}: {n} projetos rodando") }));
        }
    });
}

/// Where the data lives, and the folder that relative paths start from.
/// Uses the projects.json next to the program (or one level up) if there is one. Otherwise, %APPDATA%\Omnia.
fn folders() -> (PathBuf, PathBuf) {
    let home = || std::env::var_os("USERPROFILE").map(PathBuf::from).unwrap_or_else(|| "C:\\".into());
    let near = std::env::current_exe().ok().and_then(|e| e.ancestors().skip(1).take(2).find(|p| list_file(p).is_file()).map(Path::to_path_buf));
    let (dir, root) = match (std::env::var_os("OMNIA_DIR").map(PathBuf::from).or(near), std::env::var_os("APPDATA")) {
        (Some(d), _) => (d.clone(), d.parent().map_or_else(home, Path::to_path_buf)),
        (None, Some(a)) => (PathBuf::from(a).join("Omnia"), home()),
        (None, None) => (home().join("Omnia"), home()),
    };
    (dir, std::env::var_os("OMNIA_ROOT").map(PathBuf::from).unwrap_or(root))
}
/// The first time, creates the empty list and the file that explains how to edit it.
fn prepare(dir: &Path, root: &Path) {
    let _ = fs::create_dir_all(dir);
    if !list_file(dir).exists() {
        help_file(dir);
        let v = json!({"readme": "How to edit: see HOW-TO-EDIT.md in this folder.", "root": root.to_string_lossy().replace('\\', "/"), "projects": {}});
        let _ = save(&dir.join("projects.json"), &v, true);
    }
}

fn main() {
    let (dir, root) = folders();
    let cfg: Config = read_json(&dir.join("config.json")).unwrap_or_default();
    lang::set(cfg.lang == "pt");
    prepare(&dir, &root);
    let cache: Value = read_json(&dir.join("cache.json")).unwrap_or(Value::Null);
    let mut d = Data::default();
    d.sync.at = cache["at"].as_u64().unwrap_or(0);
    d.scans = cache.get("scans").and_then(|l| serde_json::from_value(l.clone()).ok()).unwrap_or_default();
    drop(cache);
    let gh: Value = read_json(&dir.join("github.json")).unwrap_or(Value::Null);
    let rs: Vec<Repo> = gh.get("rs").and_then(|r| serde_json::from_value(r.clone()).ok()).unwrap_or_default();
    d.repos = rs.into_iter().map(|r| (r.nameWithOwner.to_lowercase(), r)).collect();

    let bridge: Arc<OnceLock<AppHandle>> = Default::default();
    let bridge2 = bridge.clone();
    let procs = Procs::new(Arc::new(move |warns| {
        let Some(h) = bridge2.get() else { return };
        let _ = match warns {
            Notice::Proc(p) => {
                update_tray(h);
                h.emit("proc", p)
            }
            Notice::Reset(id) => h.emit("reset", id),
            Notice::Log(id, t) => h.emit("log", (id, t)),
        };
    }));
    let app = Arc::new(App { dir, root: Mutex::new(root.clone()), default_root: root, d: Mutex::new(d), cfg: Mutex::new(cfg), procs, quitting: false.into(), h: OnceLock::new() });
    let (a1, a2, a3) = (app.clone(), app.clone(), app.clone());

    let mut b = tauri::Builder::default();
    if std::env::var_os("OMNIA_TEST").is_none() || std::env::var_os("OMNIA_SINGLE").is_some() {
        b = b.plugin(tauri_plugin_single_instance::init(|h, _, _| show(h)));
    }
    b.plugin(tauri_plugin_autostart::init(tauri_plugin_autostart::MacosLauncher::LaunchAgent, Some(vec!["--tray"])))
        .manage(app)
        .register_uri_scheme_protocol("media", move |_, q| {
            let n = q.uri().path().trim_start_matches('/');
            let ok = !n.is_empty() && n.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'-' || c == b'.') && !n.contains("..");
            let t = match n.rsplit('.').next() { Some("svg") => "image/svg+xml", Some("png") => "image/png", _ => "image/webp" };
            match ok.then(|| fs::read(media_dir(&a1.dir).join(n)).ok()).flatten() {
                Some(b) => tauri::http::Response::builder().header("Content-Type", t).header("Cache-Control", "no-cache").body(b).unwrap(),
                None => tauri::http::Response::builder().status(404).body(vec![]).unwrap(),
            }
        })
        .invoke_handler(tauri::generate_handler![state, detail, start, stop, open, name, mark, star, trash, unlist, refresh, disks, settings, quit])
        .setup(move |ap| {
            let h = ap.handle().clone();
            let _ = bridge.set(h.clone());
            let _ = a2.h.set(h.clone());
            a2.reload(false);
            a2.read_choices();
            for _ in 0..3 {
                let a = a2.clone();
                std::thread::spawn(move || a.worker());
            }
            let a = a2.clone();
            std::thread::spawn(move || a.watch());
            let a = a2.clone();
            std::thread::spawn(move || loop {
                let at = a.d.lock().unwrap().sync.at;
                if now().saturating_sub(at) > SIX_HOURS {
                    a.refresh_all();
                    std::thread::sleep(Duration::from_secs(3600));
                }
                std::thread::sleep(Duration::from_secs(300));
            });
            TrayIconBuilder::with_id("tray")
                .icon(ap.default_window_icon().unwrap().clone())
                .tooltip(NAME)
                .menu(&menu(&h, &a2)?)
                .show_menu_on_left_click(false)
                .on_tray_icon_event(|t, e| {
                    if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = e {
                        show(t.app_handle());
                    }
                })
                .on_menu_event(|h, e| {
                    let a = h.state::<Ap>();
                    match e.id().as_ref() {
                        "open" => show(h),
                        "quit" => quit(h.clone(), a),
                        id => {
                            if let Some(i) = id.strip_prefix("stop:") {
                                let _ = a.procs.stop(i);
                            } else if let Some(u) = id.strip_prefix("url:").and_then(|i| a.procs.url(i)) {
                                let _ = open_url(&u);
                            }
                        }
                    }
                })
                .build(ap)?;
            if !std::env::args().any(|x| x == "--tray" || x == "--bandeja") {
                show(&h);
            }
            Ok(())
        })
        .on_window_event(|w, e| {
            if let tauri::WindowEvent::CloseRequested { .. } = e {
                save_window(&w.state::<Ap>(), w);
            }
        })
        .build(tauri::generate_context!())
        .expect("could not open Omnia")
        .run(move |_, e| {
            if let RunEvent::ExitRequested { api, code, .. } = e {
                // Closing the window only ends the app if the tray is off and nothing is running.
                let fica = a3.cfg.lock().unwrap().tray || !a3.procs.running().is_empty();
                if code.is_none() && fica && !a3.quitting.load(Ordering::SeqCst) {
                    api.prevent_exit();
                }
            }
        });
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Only checks paths. Nothing is moved here.
    #[test]
    fn knows_what_a_folder_holds() {
        let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src").canonicalize().unwrap();
        let up = src.parent().unwrap();
        assert!(holds(up, &src) && holds(&src, &src) && holds(&src, &src.join("main.rs")));
        assert!(!holds(&src, up) && !holds(&src, &up.join("ui")) && !holds(&src, &src.join("missing")));
        assert!(src.ancestors().last().unwrap().parent().is_none());
    }
}
