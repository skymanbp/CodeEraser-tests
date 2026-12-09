//! The census's corpus reader: every in-scope file of one corpus
//! (C, C++, Rust) with its text, its own jump macros (macros.rs) and
//! its tree readings (rules.rs); the macro lines go to the log.

use super::macros::{defs, jump_set, words};
use super::rules::{Reading, reading};
use crate::eval_lang_parts::freezing::walked;
use crate::eval_lang_parts::generate::{blob, tree_paths};
use codeeraser::scan::lang::Lang;
use serde_json::json;
use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::path::Path;

/// One file of a corpus, read once.
pub struct File {
    pub path: String,
    pub lang: Lang,
    pub text: String,
    pub jump: BTreeSet<String>,
    pub reading: Reading,
}

fn lang_of(path: &str) -> Option<Lang> {
    Lang::from_path(Path::new(path)).filter(|l| matches!(l, Lang::C | Lang::Cpp | Lang::Rust))
}

/// The in-scope paths and texts: the product's walk, or every tracked
/// file under the prefix.
fn texts(repo: &str, tip: &str, prefix: Option<&str>) -> Vec<(String, String)> {
    if let Some(prefix) = prefix {
        let paths = tree_paths(repo, tip).into_iter();
        let ours = paths.filter(|p| p.starts_with(prefix) && lang_of(p).is_some());
        return ours
            .map(|p| (blob(repo, tip, &p), p))
            .map(|(t, p)| (p, t))
            .collect();
    }
    let row = |p: &str, t: &str| json!({"path": p, "text": t});
    let (rows, _) = walked(repo, tip, &|p| lang_of(p).is_some(), &row);
    let field = |r: &serde_json::Value, k: &str| r[k].as_str().expect("field").to_string();
    rows.iter()
        .map(|r| (field(r, "path"), field(r, "text")))
        .collect()
}

/// Every in-scope file read, with its own jump macros; the macro lines
/// go to the log.
pub fn read(
    repo: &str,
    name: &str,
    tip: &str,
    prefix: Option<&str>,
    log: &mut String,
) -> Vec<File> {
    let mut out = Vec::new();
    for (path, text) in texts(repo, tip, prefix) {
        let lang = lang_of(&path).expect("in scope");
        let tree = codeeraser::scan::ast::parse_lang(&text, lang).expect("parses");
        let d = defs(tree.root_node(), text.as_bytes(), lang);
        let jump = jump_set(&d, lang);
        for m in &jump {
            let direct: Vec<&String> = d.tokens[m]
                .iter()
                .filter(|t| words(lang).contains(&t.as_str()))
                .collect();
            let at = d.line[m];
            let _ = writeln!(log, "macro {name} {path}:{at} {m} direct={direct:?}");
        }
        for m in d.rep_only.iter().filter(|m| !jump.contains(*m)) {
            let _ = writeln!(log, "rep-only {name} {path}:{} {m}", d.line[m]);
        }
        let reading = reading(&text, lang);
        out.push(File {
            path,
            lang,
            text,
            jump,
            reading,
        });
    }
    out
}
