// Omnia: todos os seus projetos em um lugar. Ao fechar a janela, o motor da tela é desligado e só este processo fica na bandeja.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod lista;
mod procs;
mod varre;

use lista::{Lista, Repo, Tela};
use notify::Watcher;
use procs::{Aviso, Procs};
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
use varre::{agora, Lido};

const SEIS_HORAS: u64 = 6 * 3_600_000;

#[derive(Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
struct Config {
    bandeja: bool,
    avisou: bool,
    x: Option<i32>,
    y: Option<i32>,
    larg: f64,
    alt: f64,
    cheia: bool,
}
impl Default for Config {
    fn default() -> Self {
        Config { bandeja: true, avisou: false, x: None, y: None, larg: 1320.0, alt: 860.0, cheia: false }
    }
}
#[derive(Clone, Serialize, Default)]
struct Sinc {
    lendo: bool,
    feitos: usize,
    total: usize,
    em: u64,
    erro: Option<String>,
    avisos: Vec<String>,
}
#[derive(Default)]
struct Dados {
    lista: Lista,
    lido: HashMap<String, Lido>,
    repos: HashMap<String, Repo>,
    nomes: serde_json::Map<String, Value>,
    marcados: Vec<String>,
    fila: VecDeque<String>,
    na_fila: HashSet<String>,
    sinc: Sinc,
    git_em: HashMap<String, u64>,
}
struct App {
    dir: PathBuf,
    raiz_padrao: PathBuf,
    raiz: Mutex<PathBuf>,
    d: Mutex<Dados>,
    cfg: Mutex<Config>,
    procs: Procs,
    saindo: AtomicBool,
    h: OnceLock<AppHandle>,
}
type Ap = Arc<App>;

fn le_json<T: serde::de::DeserializeOwned>(p: &Path) -> Option<T> {
    serde_json::from_str(fs::read_to_string(p).ok()?.trim_start_matches('\u{feff}')).ok()
}
/// Grava num arquivo ao lado e troca, para nunca deixar um arquivo pela metade.
fn grava(p: &Path, v: &impl Serialize, bonito: bool) -> Result<(), String> {
    let s = if bonito { serde_json::to_string_pretty(v) } else { serde_json::to_string(v) }.map_err(|e| e.to_string())?;
    let t = p.with_extension("json.novo");
    fs::write(&t, s).and_then(|_| fs::rename(&t, p)).map_err(|e| format!("Não consegui salvar {}: {e}", p.display()))
}

impl App {
    fn emite<T: Serialize + Clone>(&self, ev: &str, v: T) {
        if let Some(h) = self.h.get() {
            let _ = h.emit(ev, v);
        }
    }
    fn raiz(&self) -> PathBuf {
        self.raiz.lock().unwrap().clone()
    }
    fn telas(&self, d: &Dados) -> Vec<Tela> {
        let raiz = self.raiz();
        d.lista.iter().map(|(k, e)| lista::monta(k, e, d.lido.get(k), &d.repos, &raiz, d.na_fila.contains(k))).collect()
    }
    fn emite_um(&self, k: &str) {
        let t = {
            let d = self.d.lock().unwrap();
            d.lista.get(k).map(|e| lista::monta(k, e, d.lido.get(k), &d.repos, &self.raiz(), d.na_fila.contains(k)))
        };
        if let Some(t) = t {
            self.emite("projeto", t);
        }
    }
    fn emite_sinc(&self) {
        let s = self.d.lock().unwrap().sinc.clone();
        self.emite("sinc", s);
    }

    /// Relê o projetos.json. Com erro, a tela continua mostrando a última versão boa.
    fn recarrega(&self) {
        let texto = fs::read_to_string(self.dir.join("projetos.json")).map_err(|_| "Não encontrei o arquivo projetos.json.".to_string());
        let r = texto.as_ref().map_err(String::clone).and_then(|s| lista::le_lista(s));
        let mut raiz_mudou = false;
        if let (Ok(_), Ok(t)) = (&r, &texto) {
            let nova = lista::raiz_de(t).unwrap_or_else(|| self.raiz_padrao.clone());
            let mut atual = self.raiz.lock().unwrap();
            raiz_mudou = *atual != nova;
            *atual = nova;
        }
        if raiz_mudou {
            self.emite("raiz", self.raiz());
        }
        let telas = {
            let mut d = self.d.lock().unwrap();
            match r {
                Err(e) => {
                    d.sinc.erro = Some(e);
                    None
                }
                Ok((l, av)) => {
                    let mudou = raiz_mudou || l != d.lista || d.sinc.erro.is_some();
                    d.sinc.erro = None;
                    d.sinc.avisos = av;
                    d.lista = l;
                    mudou.then(|| {
                        let novos: Vec<String> = d.lista.iter()
                            .filter(|(k, e)| e.pasta.is_some() && !self.so_texto(e) && d.lido.get(*k).is_none_or(|l| l.sig != e.sig()))
                            .map(|(k, _)| k.clone()).collect();
                        self.enfileira(&mut d, novos);
                        self.telas(&d)
                    })
                }
            }
        };
        if let Some(t) = telas {
            self.emite("projetos", t);
        }
        self.emite_sinc();
    }
    /// Pastas do WSL não são lidas: isso ligaria o Linux a cada atualização.
    fn so_texto(&self, e: &lista::Entrada) -> bool {
        e.caminho(&self.raiz()).is_some_and(|p| varre::e_wsl(&p))
    }
    fn enfileira(&self, d: &mut Dados, ks: Vec<String>) {
        for k in ks {
            if d.na_fila.insert(k.clone()) {
                d.fila.push_back(k);
                d.sinc.total += 1;
            }
        }
        d.sinc.lendo = !d.na_fila.is_empty();
    }
    fn atualiza_tudo(self: &Arc<Self>) {
        {
            let mut d = self.d.lock().unwrap();
            let ks = d.lista.iter().filter(|(_, e)| e.pasta.is_some() && !self.so_texto(e)).map(|(k, _)| k.clone()).collect();
            self.enfileira(&mut d, ks);
        }
        self.emite_sinc();
        let eu = self.clone();
        std::thread::spawn(move || eu.github());
    }
    fn github(&self) {
        let donos: HashSet<String> = {
            let d = self.d.lock().unwrap();
            d.lista.values().filter_map(|e| e.github.as_ref()?.split('/').next().map(str::to_lowercase)).collect()
        };
        let mut rs: Vec<Repo> = vec![];
        for o in donos {
            let mut c = Command::new("gh");
            c.args(["repo", "list", &o, "--limit", "500", "--json", "nameWithOwner,isPrivate,isFork,isArchived,pushedAt,primaryLanguage,diskUsage"]);
            // Sem internet ou sem login: fica com os dados da última vez.
            let Some(v) = varre::roda(&mut c, Duration::from_secs(40)).and_then(|s| serde_json::from_str::<Vec<Repo>>(&s).ok()) else { return };
            rs.extend(v);
        }
        if rs.is_empty() {
            return;
        }
        let _ = grava(&self.dir.join("github.json"), &json!({"em": agora(), "rs": rs}), false);
        let t = {
            let mut d = self.d.lock().unwrap();
            d.repos = rs.into_iter().map(|r| (r.nameWithOwner.to_lowercase(), r)).collect();
            self.telas(&d)
        };
        self.emite("projetos", t);
    }
    fn trabalhador(self: Arc<Self>) {
        use windows_sys::Win32::System::Threading::*;
        // Prioridade de fundo: não disputa disco nem processador com o que você está usando.
        unsafe { SetThreadPriority(GetCurrentThread(), THREAD_MODE_BACKGROUND_BEGIN) };
        loop {
            let q = {
                let mut d = self.d.lock().unwrap();
                d.fila.pop_front().map(|k| {
                    let q = d.lista.get(&k).and_then(|e| {
                        let pasta = e.caminho(&self.raiz())?;
                        Some(varre::Pedido {
                            id: lista::id_de(&k), sig: e.sig(), icone: e.icone.clone(), imagens: e.imagens.clone(),
                            video: e.video.clone(), medir: !e.naoMedir, pasta,
                        })
                    });
                    (q, d.lido.get(&k).cloned(), k)
                })
            };
            let Some((q, antes, k)) = q else {
                std::thread::sleep(Duration::from_millis(150));
                continue;
            };
            let l = q.filter(|q| q.pasta.is_dir())
                .and_then(|q| {
                    let f = std::panic::AssertUnwindSafe(|| varre::projeto(&q, &self.dir.join("midia"), antes.as_ref()));
                    std::panic::catch_unwind(f).ok()
                });
            let acabou = {
                let mut d = self.d.lock().unwrap();
                if let Some(l) = l {
                    d.lido.insert(k.clone(), l);
                }
                d.na_fila.remove(&k);
                d.sinc.feitos += 1;
                let fim = d.na_fila.is_empty();
                if fim {
                    let grande = d.sinc.total >= 50;
                    (d.sinc.lendo, d.sinc.feitos, d.sinc.total) = (false, 0, 0);
                    if grande {
                        d.sinc.em = agora();
                    }
                }
                fim.then(|| self.cache(&d))
            };
            if let Some(c) = acabou {
                let _ = grava(&self.dir.join("cache.json"), &c, false);
            }
            self.emite_um(&k);
            self.emite_sinc();
        }
    }
    fn cache(&self, d: &Dados) -> Value {
        json!({"em": d.sinc.em, "lido": d.lista.keys().filter_map(|k| Some((k.clone(), serde_json::to_value(d.lido.get(k)?).ok()?))).collect::<serde_json::Map<_, _>>()})
    }
    /// Confere só o Git do projeto aberto, sem reler a pasta inteira.
    fn confere_git(self: &Arc<Self>, k: &str) {
        let p = {
            let mut d = self.d.lock().unwrap();
            if d.git_em.get(k).is_some_and(|t| agora() - t < 20_000) || d.na_fila.contains(k) {
                return;
            }
            d.git_em.insert(k.into(), agora());
            d.lista.get(k).filter(|e| !self.so_texto(e)).and_then(|e| e.caminho(&self.raiz()))
        };
        let (Some(p), eu, k) = (p, self.clone(), k.to_string()) else { return };
        std::thread::spawn(move || {
            let g = varre::git_info(&p);
            let mudou = {
                let mut d = eu.d.lock().unwrap();
                match d.lido.get_mut(&k) {
                    Some(l) if l.git != g => {
                        l.git = g;
                        true
                    }
                    _ => false,
                }
            };
            if mudou {
                eu.emite_um(&k);
                eu.emite("detalhe", &k);
            }
        });
    }
    fn le_escolhas(&self) {
        let nomes: Option<serde_json::Map<String, Value>> = le_json(&self.dir.join("nomes.json"));
        let marc: Option<Vec<String>> = le_json(&self.dir.join("remover.json"));
        let (a, b) = {
            let mut d = self.d.lock().unwrap();
            (nomes.filter(|n| *n != d.nomes).inspect(|n| d.nomes = n.clone()), marc.filter(|m| *m != d.marcados).inspect(|m| d.marcados = m.clone()))
        };
        if let Some(n) = a {
            self.emite("nomes", n);
        }
        if let Some(m) = b {
            self.emite("marcados", m);
        }
    }
    fn vigia(self: Arc<Self>) {
        let (envia, recebe) = std::sync::mpsc::channel();
        let Ok(mut w) = notify::recommended_watcher(move |e: notify::Result<notify::Event>| {
            for p in e.map(|e| e.paths).unwrap_or_default() {
                if let Some(n) = p.file_name() {
                    let _ = envia.send(n.to_string_lossy().to_lowercase());
                }
            }
        }) else { return };
        if w.watch(&self.dir, notify::RecursiveMode::NonRecursive).is_err() {
            return;
        }
        while let Ok(n) = recebe.recv() {
            let mut ns = HashSet::from([n]);
            // Espera o editor terminar de salvar.
            while let Ok(n) = recebe.recv_timeout(Duration::from_millis(180)) {
                ns.insert(n);
            }
            if ns.contains("projetos.json") {
                self.recarrega();
            }
            if ns.contains("nomes.json") || ns.contains("remover.json") {
                self.le_escolhas();
            }
        }
    }
    fn salva_cfg(&self, f: impl FnOnce(&mut Config)) -> Result<(), String> {
        let c = {
            let mut c = self.cfg.lock().unwrap();
            f(&mut c);
            c.clone()
        };
        grava(&self.dir.join("config.json"), &c, true)
    }
}

/* ---------- pedidos da tela ---------- */
type Res<T = ()> = Result<T, String>;

#[tauri::command(async)]
fn estado(a: State<Ap>) -> Value {
    let d = a.d.lock().unwrap();
    json!({"projetos": a.telas(&d), "procs": a.procs.todos(), "nomes": d.nomes, "marcados": d.marcados, "sinc": d.sinc,
        "raiz": a.raiz(), "versao": env!("CARGO_PKG_VERSION")})
}
#[tauri::command(async)]
fn detalhe(a: State<Ap>, k: String, conferir: bool) -> Value {
    if conferir {
        a.confere_git(&k);
    }
    let d = a.d.lock().unwrap();
    d.lido.get(&k).map(|l| json!({"arv": l.arv, "rm": l.rm, "log": l.git.as_ref().map(|g| &g.log)})).unwrap_or(Value::Null)
}
#[tauri::command(async)]
fn iniciar(a: State<Ap>, k: String, i: usize) -> Res {
    let (ac, p) = {
        let d = a.d.lock().unwrap();
        let e = d.lista.get(&k).ok_or("Projeto desconhecido.")?;
        (e.acoes.get(i).cloned().ok_or("Ação desconhecida.")?, e.caminho(&a.raiz()).ok_or("Este projeto não está no PC.")?)
    };
    a.procs.iniciar(&k, i, &ac, &p)
}
#[tauri::command(async)]
fn parar(a: State<Ap>, id: String) -> Res {
    a.procs.parar(&id)
}
fn abre_endereco(u: &str) -> Res {
    if !(u.starts_with("http://") || u.starts_with("https://")) {
        return Err("Endereço recusado.".into());
    }
    Command::new("rundll32.exe").args(["url.dll,FileProtocolHandler", u]).spawn().map(|_| ()).map_err(|e| e.to_string())
}
/// A tela só diz qual projeto; o endereço vem sempre da lista ou do processo.
#[tauri::command(async)]
fn abrir(a: State<Ap>, k: Option<String>, id: Option<String>, oque: Option<String>) -> Res {
    if let Some(id) = id {
        return abre_endereco(&a.procs.url(&id).ok_or("Ainda não tem endereço.")?);
    }
    let p = match oque.as_deref() {
        Some("lista") => a.dir.join("projetos.json"),
        Some("ajuda") => a.dir.join("LEIA-ME.md"),
        _ => {
            let (p, g) = {
                let d = a.d.lock().unwrap();
                let e = k.as_ref().and_then(|k| d.lista.get(k)).ok_or("Projeto desconhecido.")?;
                (e.caminho(&a.raiz()), e.github.clone())
            };
            match (p, g) {
                (Some(p), _) => p,
                (_, Some(g)) => return abre_endereco(&format!("https://github.com/{g}")),
                _ => return Err("Sem endereço.".into()),
            }
        }
    };
    if !varre::e_wsl(&p) && !p.exists() {
        return Err(format!("Não encontrei {}", p.display()));
    }
    Command::new("explorer.exe").raw_arg(format!("\"{}\"", p.display())).spawn().map(|_| ()).map_err(|e| e.to_string())
}
#[tauri::command(async)]
fn nome(a: State<Ap>, k: String, nome: String) -> Res {
    let n: String = nome.trim().chars().take(100).collect();
    let m = {
        let mut d = a.d.lock().unwrap();
        if !d.lista.contains_key(&k) {
            return Err("Projeto desconhecido.".into());
        }
        if n.is_empty() {
            d.nomes.shift_remove(&k);
        } else {
            d.nomes.insert(k, n.into());
        }
        d.nomes.clone()
    };
    grava(&a.dir.join("nomes.json"), &m, true)?;
    a.emite("nomes", m);
    Ok(())
}
/// Só guarda a marcação. Este programa não apaga nada.
#[tauri::command(async)]
fn marcar(a: State<Ap>, k: String, on: bool) -> Res {
    let m = {
        let mut d = a.d.lock().unwrap();
        if !d.lista.contains_key(&k) {
            return Err("Projeto desconhecido.".into());
        }
        d.marcados.retain(|x| *x != k);
        if on {
            d.marcados.push(k);
        }
        d.marcados.clone()
    };
    grava(&a.dir.join("remover.json"), &m, true)?;
    a.emite("marcados", m);
    Ok(())
}
/// Tamanho e espaço livre dos discos em que há projetos.
#[tauri::command(async)]
fn discos(a: State<Ap>) -> Vec<Value> {
    use windows_sys::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;
    let ls: std::collections::BTreeSet<char> = {
        let d = a.d.lock().unwrap();
        d.lista.values().filter_map(|e| {
            let p = e.caminho(&a.raiz())?.to_string_lossy().into_owned();
            (p.as_bytes().get(1) == Some(&b':')).then(|| p.chars().next().unwrap_or('C').to_ascii_uppercase())
        }).collect()
    };
    ls.into_iter().filter_map(|l| {
        let r: Vec<u16> = format!("{l}:\\\0").encode_utf16().collect();
        let (mut livre, mut total) = (0u64, 0u64);
        let ok = unsafe { GetDiskFreeSpaceExW(r.as_ptr(), &mut livre, &mut total, std::ptr::null_mut()) } != 0;
        ok.then(|| json!({"d": format!("{l}:"), "livre": livre, "total": total}))
    }).collect()
}
#[tauri::command(async)]
fn atualizar(a: State<Ap>) {
    a.atualiza_tudo();
}
#[tauri::command(async)]
fn ajustes(h: AppHandle, a: State<Ap>, bandeja: Option<bool>, windows: Option<bool>) -> Res<Value> {
    if let Some(b) = bandeja {
        a.salva_cfg(|c| c.bandeja = b)?;
    }
    let al = h.autolaunch();
    if let Some(w) = windows {
        if w { al.enable() } else { al.disable() }.map_err(|e| e.to_string())?;
    }
    let b = a.cfg.lock().unwrap().bandeja;
    Ok(json!({"bandeja": b, "windows": al.is_enabled().unwrap_or(false)}))
}
#[tauri::command(async)]
fn sair(h: AppHandle, a: State<Ap>) {
    a.saindo.store(true, Ordering::SeqCst);
    h.exit(0);
}

/* ---------- janela e bandeja ---------- */
fn mostra(h: &AppHandle) {
    if let Some(w) = h.get_webview_window("principal") {
        let _ = w.unminimize();
        let _ = w.show();
        let _ = w.set_focus();
        return;
    }
    let h = h.clone();
    // Criar a janela fora do laço de eventos evita travar no Windows.
    std::thread::spawn(move || {
        let a = h.state::<Ap>().inner().clone();
        let c = a.cfg.lock().unwrap().clone();
        let teste = std::env::var_os("OMNIA_TESTE").is_some();
        let mut b = WebviewWindowBuilder::new(&h, "principal", WebviewUrl::default())
            .title("Omnia")
            .inner_size(c.larg.max(640.0), c.alt.max(480.0))
            .min_inner_size(640.0, 480.0)
            .decorations(false)
            .shadow(true)
            .visible(false)
            .data_directory(if a.dir.join("app").is_dir() { a.dir.join("app").join("tela") } else { a.dir.join("tela") })
            .on_navigation(|u| u.host_str() == Some("tauri.localhost") || u.scheme() == "tauri");
        if teste {
            let porta = std::env::var("OMNIA_TESTE").unwrap_or_default();
            b = b.position(-9000.0, 0.0).skip_taskbar(true).focused(false)
                .additional_browser_args(&format!("--remote-debugging-port={porta} --disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection,CalculateNativeWinOcclusion"));
        }
        let Ok(w) = b.build() else { return };
        if !teste {
            // Volta para onde estava, se aquele monitor ainda existir.
            let vale = |x: i32, y: i32| w.available_monitors().unwrap_or_default().iter().any(|m| {
                let (p, s) = (m.position(), m.size());
                x + 80 >= p.x && y >= p.y - 8 && x + 80 < p.x + s.width as i32 && y + 40 < p.y + s.height as i32
            });
            match (c.x, c.y) {
                (Some(x), Some(y)) if vale(x, y) => {
                    let _ = w.set_position(tauri::PhysicalPosition::new(x, y));
                }
                _ => {
                    let _ = w.center();
                }
            }
            if c.cheia {
                let _ = w.maximize();
            }
        }
        let _ = w.show();
        if !teste {
            let _ = w.set_focus();
        }
    });
}
fn guarda_janela(a: &App, w: &tauri::Window) {
    if std::env::var_os("OMNIA_TESTE").is_some() || w.is_minimized().unwrap_or(false) {
        return;
    }
    let cheia = w.is_maximized().unwrap_or(false);
    let (p, s, f) = (w.outer_position().ok(), w.inner_size().ok(), w.scale_factor().unwrap_or(1.0));
    let _ = a.salva_cfg(|c| {
        c.cheia = cheia;
        if let (false, Some(p), Some(s)) = (cheia, p, s) {
            (c.x, c.y) = (Some(p.x), Some(p.y));
            (c.larg, c.alt) = (s.width as f64 / f, s.height as f64 / f);
        }
    });
}
fn menu(h: &AppHandle, a: &App) -> tauri::Result<Menu<tauri::Wry>> {
    let m = Menu::with_items(h, &[&MenuItem::with_id(h, "abrir", "Abrir o Omnia", true, None::<&str>)?])?;
    let r = a.procs.rodando();
    if !r.is_empty() {
        m.append(&PredefinedMenuItem::separator(h)?)?;
        let d = a.d.lock().unwrap();
        for p in r {
            let n = d.lista.get(&p.k).map_or(p.k.clone(), |e| e.nome.clone());
            let s = Submenu::new(h, n, true)?;
            if p.url.is_some() {
                s.append(&MenuItem::with_id(h, format!("url:{}", p.id), "Abrir no navegador", true, None::<&str>)?)?;
            }
            s.append(&MenuItem::with_id(h, format!("parar:{}", p.id), "Parar", true, None::<&str>)?)?;
            m.append(&s)?;
        }
    }
    m.append(&PredefinedMenuItem::separator(h)?)?;
    m.append(&MenuItem::with_id(h, "sair", "Sair e parar tudo", true, None::<&str>)?)?;
    Ok(m)
}
fn atualiza_bandeja(h: &AppHandle) {
    let h2 = h.clone();
    let _ = h.run_on_main_thread(move || {
        let a = h2.state::<Ap>().inner().clone();
        if let (Some(t), Ok(m)) = (h2.tray_by_id("bandeja"), menu(&h2, &a)) {
            let n = a.procs.rodando().len();
            let _ = t.set_menu(Some(m));
            let _ = t.set_tooltip(Some(match n { 0 => "Omnia".into(), 1 => "Omnia: 1 projeto rodando".to_string(), n => format!("Omnia: {n} projetos rodando") }));
        }
    });
}

/// Onde ficam os dados e a pasta que serve de base para os caminhos relativos.
/// Se houver um projetos.json ao lado do programa (ou um nível acima), usa esse. Senão, usa %APPDATA%\Omnia.
fn pastas() -> (PathBuf, PathBuf) {
    let casa = || std::env::var_os("USERPROFILE").map(PathBuf::from).unwrap_or_else(|| "C:\\".into());
    let perto = std::env::current_exe().ok().and_then(|e| e.ancestors().skip(1).take(2).find(|p| p.join("projetos.json").is_file()).map(Path::to_path_buf));
    let (dir, raiz) = match (std::env::var_os("OMNIA_DIR").map(PathBuf::from).or(perto), std::env::var_os("APPDATA")) {
        (Some(d), _) => (d.clone(), d.parent().map_or_else(casa, Path::to_path_buf)),
        (None, Some(a)) => (PathBuf::from(a).join("Omnia"), casa()),
        (None, None) => (casa().join("Omnia"), casa()),
    };
    (dir, std::env::var_os("OMNIA_RAIZ").map(PathBuf::from).unwrap_or(raiz))
}
/// Na primeira vez, cria a lista vazia e o arquivo que explica como editar.
fn prepara(dir: &Path, raiz: &Path) {
    let _ = fs::create_dir_all(dir);
    if !dir.join("projetos.json").exists() {
        let v = json!({"leiame": "Como editar: veja o LEIA-ME.md nesta pasta.", "raiz": raiz.to_string_lossy().replace('\\', "/"), "projetos": {}});
        let _ = grava(&dir.join("projetos.json"), &v, true);
    }
    if !dir.join("LEIA-ME.md").exists() {
        let _ = fs::write(dir.join("LEIA-ME.md"), include_str!("../docs/LEIA-ME.md"));
    }
}

fn main() {
    let (dir, raiz) = pastas();
    prepara(&dir, &raiz);
    let cfg: Config = le_json(&dir.join("config.json")).unwrap_or_default();
    let cache: Value = le_json(&dir.join("cache.json")).unwrap_or(Value::Null);
    let mut d = Dados::default();
    d.sinc.em = cache["em"].as_u64().unwrap_or(0);
    d.lido = cache.get("lido").and_then(|l| serde_json::from_value(l.clone()).ok()).unwrap_or_default();
    drop(cache);
    let gh: Value = le_json(&dir.join("github.json")).unwrap_or(Value::Null);
    let rs: Vec<Repo> = gh.get("rs").and_then(|r| serde_json::from_value(r.clone()).ok()).unwrap_or_default();
    d.repos = rs.into_iter().map(|r| (r.nameWithOwner.to_lowercase(), r)).collect();

    let ponte: Arc<OnceLock<AppHandle>> = Default::default();
    let ponte2 = ponte.clone();
    let procs = Procs::novo(Arc::new(move |av| {
        let Some(h) = ponte2.get() else { return };
        let _ = match av {
            Aviso::Proc(p) => {
                atualiza_bandeja(h);
                h.emit("proc", p)
            }
            Aviso::Zera(id) => h.emit("zera", id),
            Aviso::Log(id, t) => h.emit("log", (id, t)),
        };
    }));
    let app = Arc::new(App { dir, raiz: Mutex::new(raiz.clone()), raiz_padrao: raiz, d: Mutex::new(d), cfg: Mutex::new(cfg), procs, saindo: false.into(), h: OnceLock::new() });
    let (a1, a2, a3) = (app.clone(), app.clone(), app.clone());

    let mut b = tauri::Builder::default();
    if std::env::var_os("OMNIA_TESTE").is_none() || std::env::var_os("OMNIA_UNICO").is_some() {
        b = b.plugin(tauri_plugin_single_instance::init(|h, _, _| mostra(h)));
    }
    b.plugin(tauri_plugin_autostart::init(tauri_plugin_autostart::MacosLauncher::LaunchAgent, Some(vec!["--bandeja"])))
        .manage(app)
        .register_uri_scheme_protocol("midia", move |_, q| {
            let n = q.uri().path().trim_start_matches('/');
            let ok = !n.is_empty() && n.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'-' || c == b'.') && !n.contains("..");
            let t = match n.rsplit('.').next() { Some("svg") => "image/svg+xml", Some("png") => "image/png", _ => "image/webp" };
            match ok.then(|| fs::read(a1.dir.join("midia").join(n)).ok()).flatten() {
                Some(b) => tauri::http::Response::builder().header("Content-Type", t).header("Cache-Control", "no-cache").body(b).unwrap(),
                None => tauri::http::Response::builder().status(404).body(vec![]).unwrap(),
            }
        })
        .invoke_handler(tauri::generate_handler![estado, detalhe, iniciar, parar, abrir, nome, marcar, atualizar, discos, ajustes, sair])
        .setup(move |ap| {
            let h = ap.handle().clone();
            let _ = ponte.set(h.clone());
            let _ = a2.h.set(h.clone());
            a2.recarrega();
            a2.le_escolhas();
            for _ in 0..3 {
                let a = a2.clone();
                std::thread::spawn(move || a.trabalhador());
            }
            let a = a2.clone();
            std::thread::spawn(move || a.vigia());
            let a = a2.clone();
            std::thread::spawn(move || loop {
                let em = a.d.lock().unwrap().sinc.em;
                if agora().saturating_sub(em) > SEIS_HORAS {
                    a.atualiza_tudo();
                    std::thread::sleep(Duration::from_secs(3600));
                }
                std::thread::sleep(Duration::from_secs(300));
            });
            TrayIconBuilder::with_id("bandeja")
                .icon(ap.default_window_icon().unwrap().clone())
                .tooltip("Omnia")
                .menu(&menu(&h, &a2)?)
                .show_menu_on_left_click(false)
                .on_tray_icon_event(|t, e| {
                    if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = e {
                        mostra(t.app_handle());
                    }
                })
                .on_menu_event(|h, e| {
                    let a = h.state::<Ap>();
                    match e.id().as_ref() {
                        "abrir" => mostra(h),
                        "sair" => sair(h.clone(), a),
                        id => {
                            if let Some(i) = id.strip_prefix("parar:") {
                                let _ = a.procs.parar(i);
                            } else if let Some(u) = id.strip_prefix("url:").and_then(|i| a.procs.url(i)) {
                                let _ = abre_endereco(&u);
                            }
                        }
                    }
                })
                .build(ap)?;
            if !std::env::args().any(|x| x == "--bandeja") {
                mostra(&h);
            }
            Ok(())
        })
        .on_window_event(|w, e| {
            if let tauri::WindowEvent::CloseRequested { .. } = e {
                guarda_janela(&w.state::<Ap>(), w);
            }
        })
        .build(tauri::generate_context!())
        .expect("não consegui abrir o Omnia")
        .run(move |_, e| {
            if let RunEvent::ExitRequested { api, code, .. } = e {
                // Fechar a janela só encerra o app se a bandeja estiver desligada e nada estiver rodando.
                let fica = a3.cfg.lock().unwrap().bandeja || !a3.procs.rodando().is_empty();
                if code.is_none() && fica && !a3.saindo.load(Ordering::SeqCst) {
                    api.prevent_exit();
                }
            }
        });
}
