// Lê uma pasta de projeto sem alterar nada nela: tamanho, última edição, Git, árvore, leia-me e imagens.
use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::fs;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::LazyLock;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

pub const SEM_JANELA: u32 = 0x0800_0000;
const GERADAS: &[&str] = &[
    "node_modules", ".git", "library", ".next", "target", ".venv", "venv", ".npm-cache", ".pnpm-store", ".expo", "temp",
    "logs", "obj", ".vinext", ".wrangler", ".contentlayer", "__pycache__", ".gradle", ".cxx", "pods", "dist", "build",
    "builds", "out", "release", "test-results", ".local", "uv-cache",
];
static SEGREDO: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)^(\.env(\..+)?|credentials\.json|.*\.(pem|key|p12|pfx|jks|keystore)|service-?account.*\.json)$").unwrap()
});
static SEGREDO_NAO: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)example|sample|template|^cacert\.pem$|^debug\.keystore$").unwrap());
static TOKEN: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(gh[pousr]_[A-Za-z0-9]{20,}|sk-[A-Za-z0-9_-]{20,}|AKIA[0-9A-Z]{16}|AIza[0-9A-Za-z_-]{30,}|-----BEGIN)").unwrap()
});
static LEIAME: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)^(readme|leia-me|handoff|como_usar)(\..*)?$").unwrap());
static COMENTARIO: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)<!--.*?-->").unwrap());
static REMOTO: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(?:[a-z+]+://)?(?:[^@/]*@)?[^/:]+(?::\d+/|[/:])(.+?)(?:\.git)?/?$").unwrap());

#[derive(Clone, Serialize, Deserialize, Default, PartialEq, Debug)]
pub struct Git {
    pub commits: u64,
    pub branch: String,
    pub remoto: Option<String>,
    pub falta: Option<u64>,
    pub mud: Option<u64>,
    #[serde(default)]
    pub log: Vec<(String, String)>,
}

/// O que foi lido da pasta. Fica guardado em cache.json, para o app abrir na hora.
#[derive(Clone, Serialize, Deserialize, Default, Debug)]
#[serde(default)]
pub struct Lido {
    pub sig: String,
    pub em: u64,
    pub tec: Vec<String>,
    pub arquivos: Option<u64>,
    pub bytes: Option<u64>,
    pub prop: Option<u64>,
    #[serde(rename = "mod")]
    pub modif: Option<u64>,
    pub seg: Vec<String>,
    pub git: Option<Git>,
    pub rm: Option<(String, String)>,
    pub arv: Value,
    pub ic: Option<String>,
    pub img: Vec<String>,
}

pub fn agora() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
}
pub fn e_wsl(p: &Path) -> bool {
    let s = p.to_string_lossy().replace('\\', "/").to_lowercase();
    s.starts_with("//wsl")
}

/// Roda um programa sem abrir janela e com tempo máximo. Devolve a saída se deu certo.
pub fn roda(cmd: &mut Command, limite: Duration) -> Option<String> {
    let mut f = cmd.creation_flags(SEM_JANELA).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().ok()?;
    let mut saida = f.stdout.take()?;
    let leitor = std::thread::spawn(move || {
        let mut b = Vec::new();
        let _ = std::io::Read::read_to_end(&mut saida, &mut b);
        b
    });
    let t = Instant::now();
    let certo = loop {
        match f.try_wait() {
            Ok(Some(s)) => break s.success(),
            Ok(None) if t.elapsed() > limite => {
                let _ = f.kill();
                let _ = f.wait();
                break false;
            }
            Ok(None) => std::thread::sleep(Duration::from_millis(8)),
            Err(_) => break false,
        }
    };
    let b = leitor.join().ok()?;
    certo.then(|| String::from_utf8_lossy(&b).trim_end().to_string())
}
fn git(p: &Path, args: &[&str]) -> Option<String> {
    let mut c = Command::new("git");
    c.args(["--no-optional-locks", "-c", "safe.directory=*", "-c", "core.fsmonitor=false", "-C"]).arg(p).args(args);
    c.env("GIT_TERMINAL_PROMPT", "0");
    roda(&mut c, Duration::from_secs(60))
}
pub fn dono_repo(url: &str) -> String {
    REMOTO.captures(url).map(|c| c[1].to_string()).unwrap_or_else(|| url.to_string())
}
pub fn git_info(p: &Path) -> Option<Git> {
    if !p.join(".git").exists() {
        return None;
    }
    let num = |s: Option<String>| s.and_then(|s| s.trim().parse::<u64>().ok());
    let commits = num(git(p, &["rev-list", "--count", "HEAD"])).unwrap_or(0);
    let remoto = git(p, &["remote", "get-url", "origin"]).filter(|s| !s.is_empty()).map(|u| dono_repo(&u));
    let tem = git(p, &["for-each-ref", "--count=1", "refs/remotes"]).is_some_and(|s| !s.is_empty());
    let falta = (remoto.is_some() && tem && commits > 0)
        .then(|| num(git(p, &["rev-list", "--count", "HEAD", "--not", "--remotes"])).unwrap_or(0));
    let log = if commits > 0 { git(p, &["log", "-8", "--format=%cs%x09%s"]).unwrap_or_default() } else { String::new() };
    Some(Git {
        commits,
        branch: git(p, &["branch", "--show-current"]).unwrap_or_default(),
        remoto,
        falta,
        mud: git(p, &["status", "--porcelain"]).map(|s| s.lines().count() as u64),
        log: log.lines().filter_map(|l| l.split_once('\t')).map(|(a, b)| (a.into(), b.into())).collect(),
    })
}

fn itens(d: &Path) -> Vec<(String, bool, fs::DirEntry)> {
    let Ok(r) = fs::read_dir(d) else { return vec![] };
    let mut v: Vec<_> = r
        .flatten()
        .filter_map(|e| {
            let t = e.file_type().ok()?;
            let link = t.is_symlink() || fs::read_link(e.path()).is_ok() && t.is_dir();
            Some((e.file_name().to_string_lossy().into_owned(), t.is_dir() && !link, e))
        })
        .collect();
    v.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.to_lowercase().cmp(&b.0.to_lowercase())));
    v
}
fn gerada(n: &str) -> bool {
    GERADAS.contains(&n.to_lowercase().as_str())
}
fn arvore(d: &Path, nivel: usize, n: &mut usize) -> Value {
    let es: Vec<_> = itens(d).into_iter().filter(|e| e.0 != ".git").collect();
    let mut out = vec![];
    for (nome, dir, e) in es.iter().take(if nivel == 0 { 250 } else { 25 }) {
        if *n > 450 {
            break;
        }
        *n += 1;
        out.push(if !*dir {
            json!(nome)
        } else if gerada(nome) {
            json!([nome, 1])
        } else if nivel >= 2 {
            json!([nome, 2])
        } else {
            json!([nome, arvore(&e.path(), nivel + 1, n)])
        });
    }
    if es.len() > out.len() {
        out.push(json!([format!("mais {}", es.len() - out.len()), 3]));
    }
    Value::Array(out)
}

/// Uma passada só mede o total e a parte que é sua (sem dependências nem arquivos gerados).
fn mede(raiz: &Path, l: &mut Lido) {
    let (mut total, mut arqs, mut prop, mut m) = (0u64, 0u64, 0u64, 0u64);
    let teto = agora() + 86_400_000;
    let mut fila: Vec<(PathBuf, bool)> = vec![(raiz.to_path_buf(), true)];
    while let Some((d, minha)) = fila.pop() {
        let Ok(r) = fs::read_dir(&d) else { continue };
        for e in r.flatten() {
            // No Windows estes dados vêm junto com a listagem, sem abrir cada arquivo.
            let Ok(md) = e.metadata() else { continue };
            use std::os::windows::fs::MetadataExt;
            if md.file_attributes() & 0x400 != 0 && (md.is_dir() || md.file_type().is_symlink()) {
                continue; // junção ou link: aponta para outro lugar
            }
            let nome = e.file_name().to_string_lossy().into_owned();
            if md.is_dir() {
                fila.push((e.path(), minha && !gerada(&nome)));
                continue;
            }
            total += md.len();
            arqs += 1;
            if !minha {
                continue;
            }
            prop += md.len();
            if let Some(t) = md.modified().ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map(|d| d.as_millis() as u64) {
                if t < teto {
                    m = m.max(t);
                }
            }
            if l.seg.len() < 8 && SEGREDO.is_match(&nome) && !SEGREDO_NAO.is_match(&nome) {
                let rel = e.path().strip_prefix(raiz).map(|p| p.to_string_lossy().replace('\\', "/")).unwrap_or_default();
                if !rel.contains("site-packages/") {
                    l.seg.push(rel);
                }
            }
        }
    }
    l.seg.sort();
    l.bytes = Some(total);
    l.arquivos = Some(arqs);
    l.prop = Some(prop);
    l.modif = (m > 0).then_some(m);
}

fn le(p: &Path, n: usize) -> String {
    use std::io::Read;
    let mut b = vec![];
    if let Ok(f) = fs::File::open(p) {
        let _ = f.take(n as u64).read_to_end(&mut b);
    }
    String::from_utf8_lossy(&b).trim_start_matches('\u{feff}').to_string()
}
fn tecnologias(p: &Path) -> Vec<String> {
    let j: Value = serde_json::from_str(&le(&p.join("package.json"), 1_000_000)).unwrap_or(Value::Null);
    let tem = |k: &str| ["dependencies", "devDependencies"].iter().any(|s| j[*s].get(k).is_some());
    let mut t: Vec<String> = vec![];
    let v = le(&p.join("ProjectSettings/ProjectVersion.txt"), 500);
    if let Some(v) = v.lines().find_map(|l| l.strip_prefix("m_EditorVersion: ")) {
        t.push(format!("Unity {}", v.trim()));
    }
    for (k, n) in [
        ("next", "Next.js"), ("expo", "Expo"), ("react-native", "React Native"), ("react", "React"), ("vue", "Vue"),
        ("electron", "Electron"), ("@tauri-apps/api", "Tauri"), ("three", "Three.js"), ("globe.gl", "Globe.gl"),
        ("@dimforge/rapier3d-compat", "Rapier"), ("cytoscape", "Cytoscape"), ("@mediapipe/tasks-vision", "MediaPipe"),
        ("better-sqlite3", "SQLite"), ("drizzle-orm", "Drizzle"), ("tailwindcss", "Tailwind"), ("@tailwindcss/postcss", "Tailwind"),
        ("vite", "Vite"), ("typescript", "TypeScript"), ("playwright", "Playwright"),
    ] {
        if tem(k) && !(n == "React" && tem("react-native")) && !t.iter().any(|x| x == n) {
            t.push(n.into());
        }
    }
    let nomes: Vec<String> = itens(p).into_iter().map(|e| e.0).collect();
    let ha = |n: &str| nomes.iter().any(|x| x == n);
    if ha("pyproject.toml") || nomes.iter().any(|n| n.ends_with(".py")) {
        t.push("Python".into());
    }
    if ha("Cargo.toml") {
        t.push("Rust".into());
    }
    if ha("Package.swift") {
        t.push("Swift".into());
    }
    if t.is_empty() && ha("index.html") {
        t.push("HTML".into());
    }
    t.truncate(7);
    t
}

/// Copia (SVG) ou reduz (ffmpeg) uma imagem do projeto. Só refaz quando a original mudou.
fn imagem(src: &Path, dst: &Path, larg: u32) -> bool {
    let quando = |p: &Path| fs::metadata(p).and_then(|m| m.modified()).ok();
    match (quando(src), quando(dst)) {
        (None, d) => return d.is_some(),
        (Some(s), Some(d)) if d >= s => return true,
        _ => {}
    }
    let ext = src.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
    if ext == "svg" {
        return fs::copy(src, dst).is_ok();
    }
    let mut c = Command::new("ffmpeg");
    c.args(["-y", "-v", "error"]);
    if ext == "mp4" {
        c.args(["-ss", "6"]);
    }
    c.arg("-i").arg(src).args(["-frames:v", "1", "-vf"]).arg(format!("scale='min({larg},iw)':-2"));
    c.args(["-c:v", "libwebp", "-quality", "80"]).arg(dst);
    if roda(&mut c, Duration::from_secs(40)).is_some() {
        return true;
    }
    // Sem o ffmpeg instalado, usa a imagem original, se não for enorme.
    let serve = ["png", "jpg", "jpeg", "webp", "gif", "ico"].contains(&ext.as_str());
    serve && fs::metadata(src).is_ok_and(|m| m.len() < 8_000_000) && fs::copy(src, dst).is_ok()
}

pub struct Pedido {
    pub id: String,
    pub pasta: PathBuf,
    pub sig: String,
    pub icone: Option<String>,
    pub imagens: Vec<String>,
    pub video: Option<String>,
    pub medir: bool,
}
pub fn projeto(q: &Pedido, midia: &Path, antes: Option<&Lido>) -> Lido {
    let p = &q.pasta;
    let mut l = Lido { sig: q.sig.clone(), em: agora(), ..Default::default() };
    l.git = git_info(p);
    if q.medir {
        mede(p, &mut l);
    } else if let Some(a) = antes {
        (l.bytes, l.arquivos, l.prop, l.modif) = (a.bytes, a.arquivos, a.prop, a.modif);
    }
    l.tec = tecnologias(p);
    l.arv = arvore(p, 0, &mut 0);
    if let Some(n) = itens(p).into_iter().find(|e| !e.1 && LEIAME.is_match(&e.0)).map(|e| e.0) {
        let t = COMENTARIO.replace_all(&le(&p.join(&n), 6000), "").trim().to_string();
        if !t.is_empty() && !TOKEN.is_match(&t) {
            l.rm = Some((n, t));
        }
    }
    let _ = fs::create_dir_all(midia);
    let existe = |n: String| midia.join(&n).exists().then_some(n);
    if let Some(i) = &q.icone {
        let n = format!("{}-ic.{}", q.id, if i.to_lowercase().ends_with(".svg") { "svg" } else { "webp" });
        if imagem(&p.join(i), &midia.join(&n), 160) {
            l.ic = Some(n);
        }
    } else {
        l.ic = existe(format!("{}-exe.png", q.id));
    }
    for (i, f) in q.imagens.iter().chain(q.video.iter()).enumerate() {
        let n = format!("{}-{i}.webp", q.id);
        if imagem(&p.join(f), &midia.join(&n), 1100) {
            l.img.push(n);
        }
    }
    if l.img.is_empty() {
        l.img.extend(existe(format!("{}-tela.webp", q.id)));
    }
    l
}

#[cfg(test)]
mod testes {
    use super::*;
    #[test]
    fn remoto_sem_credencial() {
        for u in ["https://github.com/a/b.git", "git@github.com:a/b.git", "https://x:segredo@github.com/a/b", "ssh://git@github.com/a/b.git"] {
            assert_eq!(dono_repo(u), "a/b", "{u}");
        }
    }
    #[test]
    fn acha_segredo() {
        for n in [".env", ".env.local", "chave.pem", "credentials.json"] {
            assert!(SEGREDO.is_match(n) && !SEGREDO_NAO.is_match(n), "{n}");
        }
        assert!(SEGREDO_NAO.is_match(".env.example"));
        assert!(!SEGREDO.is_match("teclado.ts"));
    }
}
