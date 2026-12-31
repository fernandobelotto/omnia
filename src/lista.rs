// Lê o projetos.json e junta com o que foi lido de cada pasta e do GitHub.
use crate::varre::{e_wsl, Git, Lido};
use indexmap::IndexMap;
use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

#[derive(Clone, Deserialize, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub struct Acao {
    pub nome: String,
    pub comando: Option<String>,
    pub pagina: Option<String>,
    pub programa: Option<String>,
    pub em: Option<String>,
    pub precisa: Option<String>,
    pub obs: Option<String>,
}
#[derive(Clone, Deserialize, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub struct Copia {
    pub estado: String,
    pub rotulo: String,
    pub texto: String,
}
#[allow(non_snake_case)]
#[derive(Clone, Deserialize, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub struct Entrada {
    pub nome: String,
    #[serde(default)]
    pub tipo: String,
    #[serde(default)]
    pub descricao: String,
    pub categoria: String,
    pub pasta: Option<String>,
    pub github: Option<String>,
    pub nomeSugerido: Option<String>,
    pub nota: Option<String>,
    #[serde(default)]
    pub copias: Vec<String>,
    pub icone: Option<String>,
    #[serde(default)]
    pub imagens: Vec<String>,
    pub video: Option<String>,
    #[serde(default)]
    pub acoes: Vec<Acao>,
    #[serde(default)]
    pub temMudancasMinhas: bool,
    #[serde(default)]
    pub naoMedir: bool,
    pub copia: Option<Copia>,
    pub editadoEm: Option<String>,
    pub tamanhoMB: Option<u64>,
}
pub type Lista = IndexMap<String, Entrada>;

static LINHA: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"at line (\d+) column (\d+)").unwrap());
static CAMPO: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(unknown|missing) field `([^`]+)`").unwrap());

/// Devolve a lista e os avisos. Um projeto com erro fica de fora sem derrubar os outros.
pub fn le_lista(texto: &str) -> Result<(Lista, Vec<String>), String> {
    let v: Value = serde_json::from_str(texto.trim_start_matches('\u{feff}')).map_err(|e| {
        let s = e.to_string();
        let onde = LINHA.captures(&s).map(|c| format!("na linha {}, coluna {}", &c[1], &c[2])).unwrap_or_else(|| "no arquivo".into());
        let dica = if s.contains("trailing comma") {
            "Há uma vírgula sobrando antes de fechar."
        } else if s.contains("expected `,`") {
            "Falta uma vírgula ou uma aspa."
        } else if s.contains("EOF") {
            "O arquivo termina antes da hora: falta fechar alguma chave."
        } else {
            "O texto ali não é um JSON válido."
        };
        format!("Erro {onde}. {dica}")
    })?;
    let Some(ps) = v.get("projetos").and_then(Value::as_object) else {
        return Err("O arquivo precisa ter um campo “projetos” com a lista.".into());
    };
    let (mut l, mut av) = (Lista::new(), vec![]);
    for (k, x) in ps {
        match serde_json::from_value::<Entrada>(x.clone()).map_err(|e| erro_campo(&e.to_string())).and_then(confere) {
            Ok(e) => {
                l.insert(k.clone(), e);
            }
            Err(e) => av.push(format!("{k}: {e}")),
        }
    }
    Ok((l, av))
}
/// A pasta base opcional: `"raiz": "D:/Projetos"`, ao lado de `"projetos"`.
pub fn raiz_de(texto: &str) -> Option<PathBuf> {
    let v: Value = serde_json::from_str(texto.trim_start_matches('\u{feff}')).ok()?;
    let r = v.get("raiz")?.as_str()?.trim();
    (!r.is_empty()).then(|| PathBuf::from(r.replace('/', "\\")))
}
fn erro_campo(s: &str) -> String {
    match CAMPO.captures(s) {
        Some(c) if &c[1] == "unknown" => format!("não conheço o campo “{}”.", &c[2]),
        Some(c) => format!("falta o campo “{}”.", &c[2]),
        None => format!("um campo tem o tipo errado ({s})."),
    }
}
fn confere(e: Entrada) -> Result<Entrada, String> {
    if e.nome.trim().is_empty() || e.categoria.trim().is_empty() {
        return Err("nome e categoria não podem ficar vazios.".into());
    }
    if e.pasta.is_some() == e.github.is_some() {
        return Err("use “pasta” (está no PC) ou “github” (só no GitHub), um dos dois.".into());
    }
    if let Some(a) = e.acoes.iter().find(|a| [&a.comando, &a.pagina, &a.programa].iter().filter(|x| x.is_some()).count() != 1) {
        return Err(format!("a ação “{}” precisa ter só um destes: comando, pagina ou programa.", a.nome));
    }
    Ok(e)
}

impl Entrada {
    pub fn caminho(&self, raiz: &Path) -> Option<PathBuf> {
        self.pasta.as_ref().map(|p| raiz.join(p.replace('/', "\\")))
    }
    /// Só estes campos obrigam a ler a pasta de novo; mudar texto não obriga.
    pub fn sig(&self) -> String {
        format!("{}|{}|{}|{}|{}", self.pasta.as_deref().unwrap_or(""), self.icone.as_deref().unwrap_or(""),
            self.imagens.join(","), self.video.as_deref().unwrap_or(""), self.naoMedir)
    }
}
pub fn id_de(k: &str) -> String {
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
pub struct AcaoTela {
    nome: String,
    texto: String,
    obs: Option<String>,
    programa: bool,
    falta: bool,
}
/// O que a lista da tela precisa. O resto (arquivos, commits, leia-me) só vai quando o projeto é aberto.
#[derive(Clone, Serialize, PartialEq, Debug, Default)]
pub struct Tela {
    pub k: String,
    cat: String,
    onde: &'static str,
    nome: String,
    tipo: String,
    d: String,
    pasta: String,
    cam: String,
    sug: String,
    nota: Option<String>,
    copias: Vec<String>,
    ic: Option<String>,
    img: Vec<String>,
    tec: Vec<String>,
    arquivos: Option<u64>,
    bytes: Option<u64>,
    prop: Option<u64>,
    #[serde(rename = "mod")]
    modif: Option<u64>,
    seg: Vec<String>,
    remoto: Option<String>,
    branch: String,
    pub bk: (String, String, String),
    acoes: Vec<AcaoTela>,
    privado: bool,
    arquivado: bool,
    copiado: bool,
    sumiu: bool,
    lendo: bool,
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

fn tres(a: &str, b: &str, c: impl Into<String>) -> (String, String, String) {
    (a.into(), b.into(), c.into())
}
pub fn copia_de(e: &Entrada, g: Option<&Git>) -> (String, String, String) {
    if let Some(c) = &e.copia {
        return tres(&c.estado, &c.rotulo, &c.texto);
    }
    if e.categoria == "Terceiros" && !e.temMudancasMinhas {
        return tres("terceiro", "De terceiros", "Projeto de outra pessoa; dá para baixar de novo.");
    }
    let pl = |n: u64, s: &str, p: &str| format!("{n} {}", if n == 1 { s } else { p });
    let Some(g) = g else { return tres("sem", "Sem Git", "Não tem histórico nem cópia no GitHub.") };
    if g.commits == 0 {
        return tres("sem", "Git vazio", "O Git foi criado, mas nada foi salvo nele ainda.");
    }
    if g.remoto.is_none() {
        return tres("sem", "Só neste PC", format!("{} aqui, mas nenhum GitHub configurado.", pl(g.commits, "commit", "commits")));
    }
    let mut f = vec![];
    if let Some(n) = g.falta.filter(|n| *n > 0) {
        f.push(pl(n, "commit", "commits"));
    }
    if let Some(n) = g.mud.filter(|n| *n > 0) {
        f.push(pl(n, "arquivo alterado", "arquivos alterados"));
    }
    if !f.is_empty() {
        return tres("falta", "Falta enviar", format!("{} ainda fora do GitHub.", f.join(" e ")));
    }
    tres("ok", "No GitHub", "Tudo que está aqui já foi enviado, pelo último registro local.")
}
/// "2026-10-23" ou "2026-10-23T12:00:00Z" em milissegundos.
pub fn data_ms(s: &str) -> Option<u64> {
    let n = |a: usize, b: usize| s.get(a..b)?.parse::<i64>().ok();
    let (a, m, d) = (n(0, 4)?, n(5, 7)?, n(8, 10)?);
    let (h, mi) = (n(11, 13).unwrap_or(15), n(14, 16).unwrap_or(0));
    let a2 = if m <= 2 { a - 1 } else { a };
    let era = a2.div_euclid(400);
    let yoe = a2 - era * 400;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    let dias = era * 146_097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719_468;
    u64::try_from((dias * 86_400 + h * 3600 + mi * 60) * 1000).ok()
}

pub fn monta(k: &str, e: &Entrada, l: Option<&Lido>, repos: &HashMap<String, Repo>, raiz: &Path, lendo: bool) -> Tela {
    let mut t = Tela {
        k: k.into(), cat: e.categoria.clone(), nome: e.nome.clone(), tipo: e.tipo.clone(), d: e.descricao.clone(),
        nota: e.nota.clone(), copias: e.copias.iter().map(|c| c.replace('/', "\\")).collect(), lendo, ..Default::default()
    };
    if let Some(g) = &e.github {
        let r = repos.get(&g.to_lowercase()).cloned().unwrap_or_default();
        t.onde = "github";
        t.pasta = g.clone();
        t.cam = format!("https://github.com/{g}");
        t.modif = data_ms(&r.pushedAt);
        t.bytes = (r.diskUsage > 0).then_some(r.diskUsage * 1024);
        (t.privado, t.arquivado, t.copiado) = (r.isPrivate, r.isArchived, r.isFork);
        t.tec = r.primaryLanguage.iter().filter_map(|l| l["name"].as_str().map(String::from)).collect();
        t.bk = tres("github", "Só no GitHub", "Não há cópia neste PC.");
        return t;
    }
    let p = e.caminho(raiz).unwrap_or_default();
    t.onde = if p.starts_with(raiz) { "aqui" } else { "fora" };
    t.cam = p.to_string_lossy().into_owned();
    t.pasta = p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    // Perguntar por uma pasta do WSL ligaria o Linux (WSL); essas ficam sem conferir.
    t.sumiu = !e_wsl(&p) && !p.exists();
    t.sug = e.nomeSugerido.clone().filter(|s| *s != t.pasta).unwrap_or_default();
    t.modif = e.editadoEm.as_deref().and_then(data_ms);
    t.bytes = e.tamanhoMB.map(|m| m * 1_000_000);
    if let Some(l) = l {
        (t.ic, t.img, t.tec) = (l.ic.clone(), l.img.clone(), l.tec.clone());
        (t.arquivos, t.prop) = (l.arquivos, l.prop);
        t.bytes = l.bytes.or(t.bytes);
        let commit = l.git.as_ref().and_then(|g| g.log.first()).and_then(|x| data_ms(&x.0));
        t.modif = l.modif.or(commit).or(t.modif);
        if e.categoria != "Terceiros" || e.temMudancasMinhas {
            t.seg = l.seg.clone();
        }
        t.remoto = l.git.as_ref().and_then(|g| g.remoto.clone());
        t.branch = l.git.as_ref().map(|g| g.branch.clone()).unwrap_or_default();
    }
    t.bk = if t.sumiu {
        tres("sumiu", "Pasta não encontrada", "A pasta não está mais neste endereço. Corrija a linha em projetos.json.")
    } else if l.is_none() && e.copia.is_none() {
        tres("lendo", "Lendo a pasta", "Ainda estou lendo esta pasta.")
    } else {
        copia_de(e, l.and_then(|l| l.git.as_ref()))
    };
    t.acoes = e.acoes.iter().map(|a| {
        let nec = a.programa.as_ref().or(a.precisa.as_ref());
        let falta = t.sumiu || nec.is_some_and(|n| !p.join(n).exists());
        let base = a.programa.clone().or_else(|| a.pagina.clone()).or_else(|| a.comando.clone()).unwrap_or_default();
        AcaoTela {
            nome: a.nome.clone(),
            texto: match &a.em { Some(em) if a.comando.is_some() => format!("{base}  (em {em})"), _ => base },
            obs: a.obs.clone().filter(|_| a.precisa.is_none() || falta),
            programa: a.programa.is_some(),
            falta,
        }
    }).collect();
    t
}

#[cfg(test)]
mod testes {
    use super::*;
    const BOM: &str = r#"{"projetos":{"P/a":{"nome":"A","categoria":"P","pasta":"P/a"}}}"#;
    #[test]
    fn le_e_avisa() {
        let (l, a) = le_lista(BOM).unwrap();
        assert_eq!((l.len(), a.len()), (1, 0));
        let ruim = r#"{"projetos":{"x":{"nome":"X","categoria":"P","pasta":"x","cor":1},"y":{"nome":"Y","categoria":"P","github":"a/b"},
          "z":{"categoria":"P","pasta":"z"},"w":{"nome":"W","categoria":"P","pasta":"w","acoes":[{"nome":"Ir"}]}}}"#;
        let (l, a) = le_lista(ruim).unwrap();
        assert_eq!(l.keys().collect::<Vec<_>>(), ["y"]);
        assert!(a[0].contains("“cor”") && a[1].contains("“nome”") && a[2].contains("“Ir”"), "{a:?}");
    }
    #[test]
    fn json_quebrado_diz_a_linha() {
        let e = le_lista("{\n\"projetos\": {\n\"a\": 1,\n}\n}").unwrap_err();
        assert!(e.contains("linha 4") && e.contains("vírgula"), "{e}");
    }
    #[test]
    fn raiz_opcional() {
        assert_eq!(raiz_de(r#"{"raiz":"D:/Projetos","projetos":{}}"#), Some(PathBuf::from("D:\\Projetos")));
        assert_eq!(raiz_de(BOM), None);
    }
    #[test]
    fn datas() {
        assert_eq!(data_ms("1970-01-01T00:00:00Z"), Some(0));
        assert_eq!(data_ms("2026-12-31T00:00:00Z"), Some(1_798_675_200_000));
        assert_eq!(data_ms("2024-02-29T00:00:00Z"), Some(1_709_164_800_000));
    }
    #[test]
    fn situacao_da_copia() {
        let e = &le_lista(BOM).unwrap().0["P/a"];
        let g = |c, r: Option<&str>, f, m| Git { commits: c, remoto: r.map(Into::into), falta: Some(f), mud: Some(m), ..Default::default() };
        assert_eq!(copia_de(e, None).0, "sem");
        assert_eq!(copia_de(e, Some(&g(0, None, 0, 0))).1, "Git vazio");
        assert_eq!(copia_de(e, Some(&g(3, None, 0, 0))).0, "sem");
        assert_eq!(copia_de(e, Some(&g(3, Some("a/b"), 1, 2))).2, "1 commit e 2 arquivos alterados ainda fora do GitHub.");
        assert_eq!(copia_de(e, Some(&g(3, Some("a/b"), 0, 0))).0, "ok");
    }
    #[test]
    fn identificador() {
        assert_eq!(id_de("Apps/meu_app"), "apps-meu-app");
    }
}
