// Reads projects.json and joins it with what was read from each folder and from GitHub.
use crate::scan::{is_wsl, Git, Scan};
use indexmap::IndexMap;
use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

#[derive(Clone, Deserialize, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub struct Action {
    pub name: String,
    pub command: Option<String>,
    pub page: Option<String>,
    pub program: Option<String>,
    #[serde(rename = "in")]
    pub dir: Option<String>,
    pub requires: Option<String>,
    pub hint: Option<String>,
}
#[derive(Clone, Deserialize, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub struct Backup {
    pub state: String,
    pub label: String,
    pub text: String,
}
#[derive(Clone, Deserialize, PartialEq, Debug)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Entry {
    pub name: String,
    #[serde(default, rename = "type")]
    pub kind: String,
    #[serde(default)]
    pub description: String,
    pub category: String,
    pub folder: Option<String>,
    pub github: Option<String>,
    pub suggested_name: Option<String>,
    pub note: Option<String>,
    #[serde(default)]
    pub copies: Vec<String>,
    pub icon: Option<String>,
    #[serde(default)]
    pub images: Vec<String>,
    pub video: Option<String>,
    #[serde(default)]
    pub actions: Vec<Action>,
    #[serde(default)]
    pub has_my_changes: bool,
    #[serde(default)]
    pub skip_size: bool,
    pub backup: Option<Backup>,
    pub edited_at: Option<String>,
    #[serde(rename = "sizeMB")]
    pub size_mb: Option<u64>,
}
pub type List = IndexMap<String, Entry>;

static LINE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"at line (\d+) column (\d+)").unwrap());
static FIELD: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(unknown|missing) field `([^`]+)`").unwrap());

/// Field names used by Omnia 1.0, in Portuguese. Lists written with them still work.
const OLD: &[(&str, &str)] = &[
    ("nome", "name"), ("tipo", "type"), ("descricao", "description"), ("categoria", "category"), ("pasta", "folder"),
    ("nomeSugerido", "suggestedName"), ("nota", "note"), ("copias", "copies"), ("icone", "icon"), ("imagens", "images"),
    ("acoes", "actions"), ("temMudancasMinhas", "hasMyChanges"), ("naoMedir", "skipSize"), ("copia", "backup"),
    ("editadoEm", "editedAt"), ("tamanhoMB", "sizeMB"), ("comando", "command"), ("pagina", "page"), ("programa", "program"),
    ("em", "in"), ("precisa", "requires"), ("obs", "hint"), ("estado", "state"), ("rotulo", "label"), ("texto", "text"),
];
/// Renames the old fields. The flag says whether any was found, so that messages can use the names in the file.
fn upgrade(v: &Value, old: &mut bool) -> Value {
    match v {
        Value::Object(o) => {
            let mut m = Map::new();
            for (k, x) in o {
                let new = OLD.iter().find(|n| n.0 == k).map(|n| n.1);
                *old |= new.is_some();
                let k = new.unwrap_or(k);
                let x = match (k, x.as_str()) {
                    ("state", Some("sem")) => "none".into(),
                    ("state", Some("falta")) => "pending".into(),
                    ("state", Some("terceiro")) => "thirdparty".into(),
                    _ => upgrade(x, old),
                };
                m.insert(k.into(), x);
            }
            Value::Object(m)
        }
        Value::Array(a) => a.iter().map(|x| upgrade(x, old)).collect(),
        _ => v.clone(),
    }
}
fn shown(field: &str, old: bool) -> &str {
    OLD.iter().find(|n| old && n.1 == field).map_or(field, |n| n.0)
}
/// Projects in this category belong to someone else, so they never count as missing a backup.
fn is_third_party(category: &str) -> bool {
    category == "Third-party" || category == "Terceiros"
}

/// Returns the list and the warnings. A project with an error is left out without taking the others down.
pub fn parse_list(text: &str) -> Result<(List, Vec<String>), String> {
    let v: Value = serde_json::from_str(text.trim_start_matches('\u{feff}')).map_err(|e| {
        let s = e.to_string();
        let place = LINE.captures(&s).map(|c| tr!("on line {}, column {}", "na linha {}, coluna {}", &c[1], &c[2])).unwrap_or_else(|| tr!("in the file", "no arquivo"));
        let tip = if s.contains("trailing comma") {
            tr!("There is an extra comma before the closing bracket.", "Há uma vírgula sobrando antes de fechar.")
        } else if s.contains("expected `,`") {
            tr!("A comma or a quote is missing.", "Falta uma vírgula ou uma aspa.")
        } else if s.contains("EOF") {
            tr!("The file ends too soon: a bracket was not closed.", "O arquivo termina antes da hora: falta fechar alguma chave.")
        } else {
            tr!("The text there is not valid JSON.", "O texto ali não é um JSON válido.")
        };
        tr!("Error {place}. {tip}", "Erro {place}. {tip}")
    })?;
    let Some(ps) = v.get("projects").or_else(|| v.get("projetos")).and_then(Value::as_object) else {
        return Err(tr!("The file needs a “projects” field with the list.", "O arquivo precisa ter um campo “projects” com a lista."));
    };
    let (mut l, mut warns) = (List::new(), vec![]);
    for (k, x) in ps {
        let mut old = false;
        let x = upgrade(x, &mut old);
        match serde_json::from_value::<Entry>(x).map_err(|e| field_error(&e.to_string(), old)).and_then(|e| check(e, old)) {
            Ok(e) => {
                l.insert(k.clone(), e);
            }
            Err(e) => warns.push(format!("{k}: {e}")),
        }
    }
    Ok((l, warns))
}
/// The optional base folder: `"root": "D:/Projects"`, next to `"projects"`.
pub fn root_of(text: &str) -> Option<PathBuf> {
    let v: Value = serde_json::from_str(text.trim_start_matches('\u{feff}')).ok()?;
    let r = v.get("root").or_else(|| v.get("raiz"))?.as_str()?.trim();
    (!r.is_empty()).then(|| PathBuf::from(r.replace('/', "\\")))
}
/// Takes projects out of the text of the list and leaves every other character as you wrote it.
/// Also returns what was taken out.
pub fn without(text: &str, ks: &[String]) -> Option<(String, Map<String, Value>)> {
    let b = text.as_bytes();
    let blank = |mut i: usize| {
        while b.get(i).is_some_and(u8::is_ascii_whitespace) {
            i += 1;
        }
        i
    };
    // Where the value that starts at `i` ends.
    let end = |mut i: usize| {
        let (mut depth, mut quoted) = (0, false);
        while let Some(c) = b.get(i) {
            match c {
                b'\\' if quoted => i += 1,
                b'"' => quoted = !quoted,
                _ if quoted => {}
                b'{' | b'[' => depth += 1,
                b'}' | b']' if depth == 0 => return i,
                b'}' | b']' => depth -= 1,
                b',' if depth == 0 => return i,
                _ => {}
            }
            i += 1;
        }
        i
    };
    // The fields of the object that starts at `i`: name, start, start of the value, end.
    let fields = |i: usize| {
        let (mut v, mut i) = (vec![], blank(i + 1));
        while b.get(i) == Some(&b'"') {
            let mut q = i + 1;
            while *b.get(q)? != b'"' {
                q += if b[q] == b'\\' { 2 } else { 1 };
            }
            let name: String = serde_json::from_str(text.get(i..=q)?).ok()?;
            let val = blank(blank(q + 1) + 1);
            let e = end(val);
            v.push((name, i, val, val + text.get(val..e)?.trim_end().len()));
            i = if b.get(e) == Some(&b',') { blank(e + 1) } else { e };
        }
        Some(v)
    };
    let whole: Value = serde_json::from_str(text.trim_start_matches('\u{feff}')).ok()?;
    let field = if whole.get("projects").is_some() { "projects" } else { "projetos" };
    let list = fields(text.find('{')?)?.into_iter().find(|f| f.0 == field)?.2;
    let ps = fields(list)?;
    let (mut out, mut at, mut kept) = (String::new(), 0, None);
    for (n, p) in ps.iter().enumerate() {
        if !ks.contains(&p.0) {
            kept = Some(n);
            continue;
        }
        // Cuts up to the next project. For the last ones, cuts from the end of the last one kept.
        let (from, to) = match (ps[n + 1..].iter().any(|x| !ks.contains(&x.0)), kept) {
            (true, _) => (p.1, ps[n + 1].1),
            (false, Some(k)) => (ps[k].3, p.3),
            (false, None) => (ps[0].1, p.3),
        };
        if from >= at {
            out.push_str(text.get(at..from)?);
        }
        at = to;
    }
    out.push_str(text.get(at..)?);
    // Only trusts the cut if the rest of the list is exactly the same.
    let (mut expected, mut taken) = (whole, Map::new());
    let m = expected.get_mut(field)?.as_object_mut()?;
    for k in ks {
        if let Some(v) = m.shift_remove(k) {
            taken.insert(k.clone(), v);
        }
    }
    let now: Value = serde_json::from_str(out.trim_start_matches('\u{feff}')).ok()?;
    (now == expected).then_some((out, taken))
}
fn field_error(s: &str, old: bool) -> String {
    match FIELD.captures(s) {
        Some(c) if &c[1] == "unknown" => tr!("unknown field “{}”.", "não conheço o campo “{}”.", shown(&c[2], old)),
        Some(c) => tr!("the field “{}” is missing.", "falta o campo “{}”.", shown(&c[2], old)),
        None => tr!("a field has the wrong type ({s}).", "um campo tem o tipo errado ({s})."),
    }
}
fn check(e: Entry, old: bool) -> Result<Entry, String> {
    let f = |n| shown(n, old);
    if e.name.trim().is_empty() || e.category.trim().is_empty() {
        return Err(tr!("“{}” and “{}” cannot be empty.", "“{}” e “{}” não podem ficar vazios.", f("name"), f("category")));
    }
    if e.folder.is_some() == e.github.is_some() {
        return Err(tr!("use either “{}” (on this PC) or “github” (only on GitHub).", "use “{}” (está no PC) ou “github” (só no GitHub), um dos dois.", f("folder")));
    }
    if let Some(a) = e.actions.iter().find(|a| [&a.command, &a.page, &a.program].iter().filter(|x| x.is_some()).count() != 1) {
        return Err(tr!("the action “{}” needs exactly one of these: {}, {} or {}.", "a ação “{}” precisa ter só um destes: {}, {} ou {}.", a.name, f("command"), f("page"), f("program")));
    }
    Ok(e)
}

impl Entry {
    pub fn path(&self, root: &Path) -> Option<PathBuf> {
        self.folder.as_ref().map(|p| root.join(p.replace('/', "\\")))
    }
    /// Only these fields require reading the folder again; changing text does not.
    pub fn sig(&self) -> String {
        format!("{}|{}|{}|{}|{}", self.folder.as_deref().unwrap_or(""), self.icon.as_deref().unwrap_or(""),
            self.images.join(","), self.video.as_deref().unwrap_or(""), self.skip_size)
    }
}
pub fn id_of(k: &str) -> String {
    let mut s = String::new();
    for c in k.to_lowercase().chars() {
        if c.is_ascii_alphanumeric() {
            s.push(c)
        } else if !s.ends_with('-') {
            s.push('-')
        }
    }
    s
}

#[derive(Clone, Serialize, PartialEq, Debug)]
pub struct ActionView {
    name: String,
    text: String,
    hint: Option<String>,
    program: bool,
    blocked: bool,
}
/// What the list on screen needs. The rest (files, commits, readme) is only sent when the project is opened.
#[derive(Clone, Serialize, PartialEq, Debug, Default)]
pub struct View {
    pub k: String,
    cat: String,
    place: &'static str,
    name: String,
    kind: String,
    d: String,
    folder: String,
    path: String,
    sug: String,
    note: Option<String>,
    copies: Vec<String>,
    ic: Option<String>,
    img: Vec<String>,
    tech: Vec<String>,
    files: Option<u64>,
    bytes: Option<u64>,
    own: Option<u64>,
    #[serde(rename = "mod")]
    modified: Option<u64>,
    secrets: Vec<String>,
    remote: Option<String>,
    /// Page on GitHub, when the folder has one.
    web: Option<String>,
    elsewhere: bool,
    branch: String,
    pub bk: (String, String, String),
    actions: Vec<ActionView>,
    private: bool,
    archived: bool,
    fork: bool,
    missing: bool,
    reading: bool,
}

#[allow(non_snake_case)]
#[derive(Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Repo {
    pub nameWithOwner: String,
    pub isPrivate: bool,
    pub isFork: bool,
    pub isArchived: bool,
    pub pushedAt: String,
    pub diskUsage: u64,
    pub primaryLanguage: Option<Value>,
}

fn triple(a: impl Into<String>, b: impl Into<String>, c: impl Into<String>) -> (String, String, String) {
    (a.into(), b.into(), c.into())
}
fn commits(n: u64) -> String {
    format!("{n} commit{}", if n == 1 { "" } else { "s" })
}
pub fn backup_of(e: &Entry, g: Option<&Git>) -> (String, String, String) {
    if let Some(c) = &e.backup {
        return triple(&c.state, &c.label, &c.text);
    }
    if is_third_party(&e.category) && !e.has_my_changes {
        return triple("thirdparty", tr!("Third-party", "De terceiros"), tr!("Someone else's project; you can download it again.", "Projeto de outra pessoa; dá para baixar de novo."));
    }
    let Some(g) = g else { return triple("none", tr!("No Git", "Sem Git"), tr!("No history and no copy on GitHub.", "Não tem histórico nem cópia no GitHub.")) };
    if g.commits == 0 {
        return triple("none", tr!("Empty Git", "Git vazio"), tr!("Git was set up, but nothing was committed yet.", "O Git foi criado, mas nada foi salvo nele ainda."));
    }
    if g.remote.is_none() {
        return triple("none", tr!("Only on this PC", "Só neste PC"), tr!("{} here, but no GitHub set up.", "{} aqui, mas nenhum GitHub configurado.", commits(g.commits)));
    }
    let mut f = vec![];
    if let Some(n) = g.pending.filter(|n| *n > 0) {
        f.push(commits(n));
    }
    if let Some(n) = g.changed.filter(|n| *n > 0) {
        f.push(if n == 1 { tr!("1 changed file", "1 arquivo alterado") } else { tr!("{n} changed files", "{n} arquivos alterados") });
    }
    if !f.is_empty() {
        return triple("pending", tr!("Not pushed", "Falta enviar"), tr!("{} not on GitHub yet.", "{} ainda fora do GitHub.", f.join(&tr!(" and ", " e "))));
    }
    triple("ok", tr!("On GitHub", "No GitHub"), tr!("Everything here was pushed, according to the last local record.", "Tudo que está aqui já foi enviado, pelo último registro local."))
}
/// "2026-10-23" or "2026-10-23T12:00:00Z" in milliseconds.
pub fn date_ms(s: &str) -> Option<u64> {
    let n = |a: usize, b: usize| s.get(a..b)?.parse::<i64>().ok();
    let (a, m, d) = (n(0, 4)?, n(5, 7)?, n(8, 10)?);
    let (h, mi) = (n(11, 13).unwrap_or(15), n(14, 16).unwrap_or(0));
    let a2 = if m <= 2 { a - 1 } else { a };
    let era = a2.div_euclid(400);
    let yoe = a2 - era * 400;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    let days = era * 146_097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719_468;
    u64::try_from((days * 86_400 + h * 3600 + mi * 60) * 1000).ok()
}

pub fn build_view(k: &str, e: &Entry, l: Option<&Scan>, repos: &HashMap<String, Repo>, root: &Path, reading: bool) -> View {
    let mut t = View {
        k: k.into(), cat: e.category.clone(), name: e.name.clone(), kind: e.kind.clone(), d: e.description.clone(),
        note: e.note.clone(), copies: e.copies.iter().map(|c| c.replace('/', "\\")).collect(), reading, ..Default::default()
    };
    if let Some(g) = &e.github {
        let r = repos.get(&g.to_lowercase()).cloned().unwrap_or_default();
        t.place = "github";
        t.folder = g.clone();
        t.path = format!("https://github.com/{g}");
        t.modified = date_ms(&r.pushedAt);
        t.bytes = (r.diskUsage > 0).then_some(r.diskUsage * 1024);
        (t.private, t.archived, t.fork) = (r.isPrivate, r.isArchived, r.isFork);
        t.tech = r.primaryLanguage.iter().filter_map(|l| l["name"].as_str().map(String::from)).collect();
        t.bk = triple("github", tr!("Only on GitHub", "Só no GitHub"), tr!("There is no copy on this PC.", "Não há cópia neste PC."));
        return t;
    }
    let p = e.path(root).unwrap_or_default();
    t.place = if p.starts_with(root) { "here" } else { "outside" };
    t.path = p.to_string_lossy().into_owned();
    t.folder = p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    // Asking for a WSL folder would start Linux, so those are not checked.
    t.missing = !is_wsl(&p) && !p.exists();
    t.sug = e.suggested_name.clone().filter(|s| *s != t.folder).unwrap_or_default();
    t.modified = e.edited_at.as_deref().and_then(date_ms);
    t.bytes = e.size_mb.map(|m| m * 1_000_000);
    if let Some(l) = l {
        (t.ic, t.img, t.tech) = (l.ic.clone(), l.img.clone(), l.tech.clone());
        (t.files, t.own) = (l.files, l.own);
        t.bytes = l.bytes.or(t.bytes);
        let commit = l.git.as_ref().and_then(|g| g.log.first()).and_then(|x| date_ms(&x.0));
        t.modified = l.modified.or(commit).or(t.modified);
        if !is_third_party(&e.category) || e.has_my_changes {
            t.secrets = l.secrets.clone();
        }
        t.remote = l.git.as_ref().and_then(|g| g.remote.clone());
        t.web = l.git.as_ref().and_then(|g| g.github_page());
        t.elsewhere = l.git.as_ref().is_some_and(|g| !g.host.is_empty() && g.host != "github.com");
        t.branch = l.git.as_ref().map(|g| g.branch.clone()).unwrap_or_default();
    }
    t.bk = if t.missing {
        triple("missing", tr!("Folder not found", "Pasta não encontrada"), tr!("The folder is no longer at this path.", "A pasta não está mais neste endereço."))
    } else if l.is_none() && e.backup.is_none() {
        triple("reading", tr!("Reading the folder", "Lendo a pasta"), tr!("This folder is still being read.", "Ainda estou lendo esta pasta."))
    } else {
        backup_of(e, l.and_then(|l| l.git.as_ref()))
    };
    t.actions = e.actions.iter().map(|a| {
        let needed = a.program.as_ref().or(a.requires.as_ref());
        let blocked = t.missing || needed.is_some_and(|n| !p.join(n).exists());
        let base = a.program.clone().or_else(|| a.page.clone()).or_else(|| a.command.clone()).unwrap_or_default();
        ActionView {
            name: a.name.clone(),
            text: match &a.dir { Some(dir) if a.command.is_some() => format!("{base}  ({dir})"), _ => base },
            hint: a.hint.clone().filter(|_| a.requires.is_none() || blocked),
            program: a.program.is_some(),
            blocked,
        }
    }).collect();
    t
}

#[cfg(test)]
mod tests {
    use super::*;
    const GOOD: &str = r#"{"projects":{"P/a":{"name":"A","category":"P","folder":"P/a"}}}"#;
    #[test]
    fn reads_and_warns() {
        let (l, a) = parse_list(GOOD).unwrap();
        assert_eq!((l.len(), a.len()), (1, 0));
        let bad = r#"{"projects":{"x":{"name":"X","category":"P","folder":"x","color":1},"y":{"name":"Y","category":"P","github":"a/b"},
          "z":{"category":"P","folder":"z"},"w":{"name":"W","category":"P","folder":"w","actions":[{"name":"Go"}]}}}"#;
        let (l, a) = parse_list(bad).unwrap();
        assert_eq!(l.keys().collect::<Vec<_>>(), ["y"]);
        assert!(a[0].contains("“color”") && a[1].contains("“name”") && a[2].contains("“Go”"), "{a:?}");
    }
    #[test]
    fn takes_projects_out_and_keeps_the_text() {
        let t = "\u{feff}{ \"root\": \"D:/X\",\n \"projects\": {\n  \"a\": {\"name\": \"A, \\\"}{\", \"x\": [1, {\"b\": 2}]},\n  \"b\\u0041\": {\"n\":1},\n\n  \"c\": { \"name\" : \"ção\" },\n  \"d\": {}\n }, \"z\": 1}\n";
        let cut = |ks: &[&str]| without(t, &ks.iter().map(|k| k.to_string()).collect::<Vec<_>>()).unwrap();
        assert_eq!(cut(&[]).0, t);
        assert_eq!(cut(&["bA"]).0, t.replace("\"b\\u0041\": {\"n\":1},\n\n  ", ""));
        assert_eq!(cut(&["d"]).0, t.replace(",\n  \"d\": {}", ""));
        assert_eq!(cut(&["d"]).1["d"], serde_json::json!({}));
        // Every combination has to keep the others the same; `without` checks that and returns nothing if not.
        for n in 0..16 {
            let ks: Vec<_> = ["a", "bA", "c", "d"].into_iter().enumerate().filter(|(i, _)| n >> i & 1 == 1).map(|x| x.1).collect();
            assert_eq!(cut(&ks).1.len(), ks.len());
        }
        assert!(without("{\"projects\": {", &[]).is_none());
    }
    #[test]
    fn old_portuguese_list() {
        let t = r#"{"raiz":"D:/X","projetos":{
          "a":{"nome":"A","tipo":"App","categoria":"P","pasta":"a","naoMedir":true,"tamanhoMB":3,"copia":{"estado":"sem","rotulo":"R","texto":"T"},
               "acoes":[{"nome":"Go","comando":"x","em":"sub","precisa":".env"}]},
          "b":{"categoria":"P","pasta":"b"},"c":{"nome":"C","categoria":"P","pasta":"c","acoes":[{"nome":"Go"}]}}}"#;
        let (l, w) = parse_list(t).unwrap();
        let (e, a) = (&l["a"], &l["a"].actions[0]);
        assert_eq!((e.kind.as_str(), e.skip_size, e.size_mb, e.backup.as_ref().unwrap().state.as_str()), ("App", true, Some(3), "none"));
        assert_eq!((a.command.as_deref(), a.dir.as_deref(), a.requires.as_deref()), (Some("x"), Some("sub"), Some(".env")));
        assert!(w[0].contains("“nome”") && w[1].contains("comando, pagina or programa"), "{w:?}");
        assert_eq!(root_of(t), Some(PathBuf::from("D:\\X")));
    }
    #[test]
    fn broken_json_names_the_line() {
        let e = parse_list("{\n\"projects\": {\n\"a\": 1,\n}\n}").unwrap_err();
        assert!(e.contains("line 4") && e.contains("comma"), "{e}");
    }
    #[test]
    fn optional_root() {
        assert_eq!(root_of(r#"{"root":"D:/Projects","projects":{}}"#), Some(PathBuf::from("D:\\Projects")));
        assert_eq!(root_of(GOOD), None);
    }
    #[test]
    fn dates() {
        assert_eq!(date_ms("1970-01-01T00:00:00Z"), Some(0));
        assert_eq!(date_ms("2026-12-31T00:00:00Z"), Some(1_798_675_200_000));
        assert_eq!(date_ms("2024-02-29T00:00:00Z"), Some(1_709_164_800_000));
    }
    #[test]
    fn backup_state() {
        let e = &parse_list(GOOD).unwrap().0["P/a"];
        let g = |c, r: Option<&str>, f, m| Git { commits: c, remote: r.map(Into::into), pending: Some(f), changed: Some(m), ..Default::default() };
        assert_eq!(backup_of(e, None).0, "none");
        assert_eq!(backup_of(e, Some(&g(0, None, 0, 0))).1, "Empty Git");
        assert_eq!(backup_of(e, Some(&g(3, None, 0, 0))).0, "none");
        assert_eq!(backup_of(e, Some(&g(3, Some("a/b"), 1, 2))).2, "1 commit and 2 changed files not on GitHub yet.");
        assert_eq!(backup_of(e, Some(&g(3, Some("a/b"), 0, 0))).0, "ok");
    }
    #[test]
    fn identifier() {
        assert_eq!(id_of("Apps/my_app"), "apps-my-app");
    }
}
