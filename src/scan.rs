// Reads a project folder without changing anything in it: size, last edit, Git, file tree, readme and images.
use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::fs;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::LazyLock;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

pub const NO_WINDOW: u32 = 0x0800_0000;
const GENERATED: &[&str] = &[
    "node_modules", ".git", "library", ".next", "target", ".venv", "venv", ".npm-cache", ".pnpm-store", ".expo", "temp",
    "logs", "obj", ".vinext", ".wrangler", ".contentlayer", "__pycache__", ".gradle", ".cxx", "pods", "dist", "build",
    "builds", "out", "release", "test-results", ".local", "uv-cache",
];
static SECRET: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)^(\.env(\..+)?|credentials\.json|.*\.(pem|key|p12|pfx|jks|keystore)|service-?account.*\.json)$").unwrap()
});
static NOT_SECRET: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)example|sample|template|^cacert\.pem$|^debug\.keystore$").unwrap());
static TOKEN: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(gh[pousr]_[A-Za-z0-9]{20,}|sk-[A-Za-z0-9_-]{20,}|AKIA[0-9A-Z]{16}|AIza[0-9A-Za-z_-]{30,}|-----BEGIN)").unwrap()
});
static README: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)^(readme|leia-me|handoff|como_usar)(\..*)?$").unwrap());
static COMMENT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)<!--.*?-->").unwrap());
static REMOTE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(?:[a-z+]+://)?(?:[^@/]*@)?[^/:]+(?::\d+/|[/:])(.+?)(?:\.git)?/?$").unwrap());
static HOST: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)^(?:[a-z+]+://)?(?:[^@/]*@)?(?:www\.|ssh\.)?([^/:]+)[/:]").unwrap());
static SLUG: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^[\w.-]+/[\w.-]+$").unwrap());

#[derive(Clone, Serialize, Deserialize, Default, PartialEq, Debug)]
pub struct Git {
    pub commits: u64,
    pub branch: String,
    pub remote: Option<String>,
    /// Site of the remote, such as "github.com". Empty in caches made before version 1.6.
    #[serde(default)]
    pub host: String,
    pub pending: Option<u64>,
    pub changed: Option<u64>,
    #[serde(default)]
    pub log: Vec<(String, String)>,
}

/// What was read from the folder. Kept in cache.json so the app opens right away.
#[derive(Clone, Serialize, Deserialize, Default, Debug)]
#[serde(default)]
pub struct Scan {
    pub sig: String,
    pub at: u64,
    pub tech: Vec<String>,
    pub files: Option<u64>,
    pub bytes: Option<u64>,
    pub own: Option<u64>,
    #[serde(rename = "mod")]
    pub modified: Option<u64>,
    pub secrets: Vec<String>,
    pub git: Option<Git>,
    pub readme: Option<(String, String)>,
    pub tree: Value,
    pub ic: Option<String>,
    pub img: Vec<String>,
}

pub fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
}
pub fn is_wsl(p: &Path) -> bool {
    let s = p.to_string_lossy().replace('\\', "/").to_lowercase();
    s.starts_with("//wsl")
}

/// Runs a program without a window and with a time limit. Returns the output if it succeeded.
pub fn run(cmd: &mut Command, limit: Duration) -> Option<String> {
    let mut f = cmd.creation_flags(NO_WINDOW).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().ok()?;
    let mut output = f.stdout.take()?;
    let reader = std::thread::spawn(move || {
        let mut b = Vec::new();
        let _ = std::io::Read::read_to_end(&mut output, &mut b);
        b
    });
    let t = Instant::now();
    let success = loop {
        match f.try_wait() {
            Ok(Some(s)) => break s.success(),
            Ok(None) if t.elapsed() > limit => {
                let _ = f.kill();
                let _ = f.wait();
                break false;
            }
            Ok(None) => std::thread::sleep(Duration::from_millis(8)),
            Err(_) => break false,
        }
    };
    let b = reader.join().ok()?;
    success.then(|| String::from_utf8_lossy(&b).trim_end().to_string())
}
fn git(p: &Path, args: &[&str]) -> Option<String> {
    let mut c = Command::new("git");
    c.args(["--no-optional-locks", "-c", "safe.directory=*", "-c", "core.fsmonitor=false", "-C"]).arg(p).args(args);
    c.env("GIT_TERMINAL_PROMPT", "0");
    run(&mut c, Duration::from_secs(60))
}
pub fn repo_slug(url: &str) -> String {
    REMOTE.captures(url).map(|c| c[1].to_string()).unwrap_or_else(|| url.to_string())
}
pub fn host_of(url: &str) -> String {
    HOST.captures(url).map(|c| c[1].to_lowercase()).unwrap_or_default()
}
impl Git {
    /// Page of the repository, only when the remote really is on GitHub.
    pub fn github_page(&self) -> Option<String> {
        self.remote.as_ref().filter(|r| self.host == "github.com" && SLUG.is_match(r)).map(|r| format!("https://github.com/{r}"))
    }
}
pub fn git_info(p: &Path) -> Option<Git> {
    if !p.join(".git").exists() {
        return None;
    }
    let num = |s: Option<String>| s.and_then(|s| s.trim().parse::<u64>().ok());
    let commits = num(git(p, &["rev-list", "--count", "HEAD"])).unwrap_or(0);
    let url = git(p, &["remote", "get-url", "origin"]).filter(|s| !s.is_empty());
    let host = url.as_deref().map(host_of).unwrap_or_default();
    let remote = url.map(|u| repo_slug(&u));
    let has = git(p, &["for-each-ref", "--count=1", "refs/remotes"]).is_some_and(|s| !s.is_empty());
    let pending = (remote.is_some() && has && commits > 0)
        .then(|| num(git(p, &["rev-list", "--count", "HEAD", "--not", "--remotes"])).unwrap_or(0));
    let log = if commits > 0 { git(p, &["log", "-8", "--format=%cs%x09%s"]).unwrap_or_default() } else { String::new() };
    Some(Git {
        commits,
        branch: git(p, &["branch", "--show-current"]).unwrap_or_default(),
        remote,
        host,
        pending,
        changed: git(p, &["status", "--porcelain"]).map(|s| s.lines().count() as u64),
        log: log.lines().filter_map(|l| l.split_once('\t')).map(|(a, b)| (a.into(), b.into())).collect(),
    })
}

fn items(d: &Path) -> Vec<(String, bool, fs::DirEntry)> {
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
fn is_generated(n: &str) -> bool {
    GENERATED.contains(&n.to_lowercase().as_str())
}
fn tree(d: &Path, level: usize, n: &mut usize) -> Value {
    let es: Vec<_> = items(d).into_iter().filter(|e| e.0 != ".git").collect();
    let mut out = vec![];
    for (name, dir, e) in es.iter().take(if level == 0 { 250 } else { 25 }) {
        if *n > 450 {
            break;
        }
        *n += 1;
        out.push(if !*dir {
            json!(name)
        } else if is_generated(name) {
            json!([name, 1])
        } else if level >= 2 {
            json!([name, 2])
        } else {
            json!([name, tree(&e.path(), level + 1, n)])
        });
    }
    if es.len() > out.len() {
        out.push(json!([es.len() - out.len(), 3]));
    }
    Value::Array(out)
}

/// A single pass measures the total and your own part (without dependencies or generated files).
fn measure(root: &Path, l: &mut Scan) {
    let (mut total, mut files, mut own, mut m) = (0u64, 0u64, 0u64, 0u64);
    let ceiling = now() + 86_400_000;
    let mut queue: Vec<(PathBuf, bool)> = vec![(root.to_path_buf(), true)];
    while let Some((d, mine)) = queue.pop() {
        let Ok(r) = fs::read_dir(&d) else { continue };
        for e in r.flatten() {
            // On Windows this data comes with the listing, without opening each file.
            let Ok(md) = e.metadata() else { continue };
            use std::os::windows::fs::MetadataExt;
            if md.file_attributes() & 0x400 != 0 && (md.is_dir() || md.file_type().is_symlink()) {
                continue; // junction or link: it points somewhere else
            }
            let name = e.file_name().to_string_lossy().into_owned();
            if md.is_dir() {
                queue.push((e.path(), mine && !is_generated(&name)));
                continue;
            }
            total += md.len();
            files += 1;
            if !mine {
                continue;
            }
            own += md.len();
            if let Some(t) = md.modified().ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map(|d| d.as_millis() as u64) {
                if t < ceiling {
                    m = m.max(t);
                }
            }
            if l.secrets.len() < 8 && SECRET.is_match(&name) && !NOT_SECRET.is_match(&name) {
                let rel = e.path().strip_prefix(root).map(|p| p.to_string_lossy().replace('\\', "/")).unwrap_or_default();
                if !rel.contains("site-packages/") {
                    l.secrets.push(rel);
                }
            }
        }
    }
    l.secrets.sort();
    l.bytes = Some(total);
    l.files = Some(files);
    l.own = Some(own);
    l.modified = (m > 0).then_some(m);
}

fn read(p: &Path, n: usize) -> String {
    use std::io::Read;
    let mut b = vec![];
    if let Ok(f) = fs::File::open(p) {
        let _ = f.take(n as u64).read_to_end(&mut b);
    }
    String::from_utf8_lossy(&b).trim_start_matches('\u{feff}').to_string()
}
fn technologies(p: &Path) -> Vec<String> {
    let j: Value = serde_json::from_str(&read(&p.join("package.json"), 1_000_000)).unwrap_or(Value::Null);
    let has = |k: &str| ["dependencies", "devDependencies"].iter().any(|s| j[*s].get(k).is_some());
    let mut t: Vec<String> = vec![];
    let v = read(&p.join("ProjectSettings/ProjectVersion.txt"), 500);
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
        if has(k) && !(n == "React" && has("react-native")) && !t.iter().any(|x| x == n) {
            t.push(n.into());
        }
    }
    let names: Vec<String> = items(p).into_iter().map(|e| e.0).collect();
    let present = |n: &str| names.iter().any(|x| x == n);
    if present("pyproject.toml") || names.iter().any(|n| n.ends_with(".py")) {
        t.push("Python".into());
    }
    if present("Cargo.toml") {
        t.push("Rust".into());
    }
    if present("Package.swift") {
        t.push("Swift".into());
    }
    if t.is_empty() && present("index.html") {
        t.push("HTML".into());
    }
    t.truncate(7);
    t
}

/// Copies (SVG) or shrinks (ffmpeg) a project image. Only done again when the original changed.
fn image(src: &Path, dst: &Path, width: u32) -> bool {
    let when = |p: &Path| fs::metadata(p).and_then(|m| m.modified()).ok();
    match (when(src), when(dst)) {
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
    c.arg("-i").arg(src).args(["-frames:v", "1", "-vf"]).arg(format!("scale='min({width},iw)':-2"));
    c.args(["-c:v", "libwebp", "-quality", "80"]).arg(dst);
    if run(&mut c, Duration::from_secs(40)).is_some() {
        return true;
    }
    // Without ffmpeg installed, uses the original image unless it is huge.
    let usable = ["png", "jpg", "jpeg", "webp", "gif", "ico"].contains(&ext.as_str());
    usable && fs::metadata(src).is_ok_and(|m| m.len() < 8_000_000) && fs::copy(src, dst).is_ok()
}

pub struct Request {
    pub id: String,
    pub folder: PathBuf,
    pub sig: String,
    pub icon: Option<String>,
    pub images: Vec<String>,
    pub video: Option<String>,
    pub measure: bool,
}
pub fn project(q: &Request, media: &Path, before: Option<&Scan>) -> Scan {
    let p = &q.folder;
    let mut l = Scan { sig: q.sig.clone(), at: now(), ..Default::default() };
    l.git = git_info(p);
    if q.measure {
        measure(p, &mut l);
    } else if let Some(a) = before {
        (l.bytes, l.files, l.own, l.modified) = (a.bytes, a.files, a.own, a.modified);
    }
    l.tech = technologies(p);
    l.tree = tree(p, 0, &mut 0);
    if let Some(n) = items(p).into_iter().find(|e| !e.1 && README.is_match(&e.0)).map(|e| e.0) {
        let t = COMMENT.replace_all(&read(&p.join(&n), 6000), "").trim().to_string();
        if !t.is_empty() && !TOKEN.is_match(&t) {
            l.readme = Some((n, t));
        }
    }
    let _ = fs::create_dir_all(media);
    let existing = |n: String| media.join(&n).exists().then_some(n);
    if let Some(i) = &q.icon {
        let n = format!("{}-ic.{}", q.id, if i.to_lowercase().ends_with(".svg") { "svg" } else { "webp" });
        if image(&p.join(i), &media.join(&n), 160) {
            l.ic = Some(n);
        }
    } else {
        l.ic = existing(format!("{}-exe.png", q.id));
    }
    for (i, f) in q.images.iter().chain(q.video.iter()).enumerate() {
        let n = format!("{}-{i}.webp", q.id);
        if image(&p.join(f), &media.join(&n), 1100) {
            l.img.push(n);
        }
    }
    if l.img.is_empty() {
        l.img.extend(existing(format!("{}-screen.webp", q.id)).or_else(|| existing(format!("{}-tela.webp", q.id))));
    }
    l
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn remote_without_credentials() {
        for u in ["https://github.com/a/b.git", "git@github.com:a/b.git", "https://x:secret@github.com/a/b", "ssh://git@github.com/a/b.git"] {
            assert_eq!(repo_slug(u), "a/b", "{u}");
        }
    }
    #[test]
    fn github_page_only_for_github() {
        let page = |u: &str| Git { remote: Some(repo_slug(u)), host: host_of(u), ..Default::default() }.github_page();
        for u in ["https://github.com/a/b.git", "git@github.com:a/b.git", "https://x:secret@GitHub.com/a/b", "ssh://git@github.com/a/b.git", "ssh://git@ssh.github.com:443/a/b.git", "https://www.github.com/a/b"] {
            assert_eq!(page(u).as_deref(), Some("https://github.com/a/b"), "{u}");
        }
        for u in ["https://gitlab.com/a/b.git", "git@example.com:a/b.git", "https://github.com.example.com/a/b", "https://example.com/github.com/a", "C:/work/b.git", "../b.git"] {
            assert_eq!(page(u), None, "{u}");
        }
    }
    #[test]
    fn finds_secrets() {
        for n in [".env", ".env.local", "server.pem", "credentials.json"] {
            assert!(SECRET.is_match(n) && !NOT_SECRET.is_match(n), "{n}");
        }
        assert!(NOT_SECRET.is_match(".env.example"));
        assert!(!SECRET.is_match("keyboard.ts"));
    }
}
