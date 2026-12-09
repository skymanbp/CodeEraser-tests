//! The census's readings of one file (census.rs): the jump
//! macros it defines and the places it invokes a macro by name. A
//! measurement only, read off the tree-sitter tree the product parses;
//! the definition it measures is the flow-macro brief's F1 and F2.
//!
//! F1: a macro whose body holds a jump word as a whole token outside
//! strings, characters and comments, or names another jump macro of
//! the same file (the closure). C / C++: `#define` with a value, the
//! value's raw text; Rust: `macro_rules!`, every transcriber. A Rust
//! `?` that closes a `$( … )` repetition is a repetition operator, not
//! the try operator: counted apart (`rep_only`), never a jump.

use codeeraser::scan::lang::Lang;
use std::collections::{BTreeMap, BTreeSet};
use tree_sitter::Node;

/// The jump words of a language.
pub fn words(lang: Lang) -> &'static [&'static str] {
    match lang {
        Lang::C => &["break", "continue", "return", "goto"],
        Lang::Cpp => &["break", "continue", "return", "goto", "throw", "co_return"],
        Lang::Rust => &["break", "continue", "return", "?"],
        _ => &[],
    }
}

/// One file's macro definitions read: each name's body tokens (every
/// definition of the name pooled), and the names whose only jump token
/// was a repetition `?`.
#[derive(Default)]
pub struct Defs {
    pub tokens: BTreeMap<String, BTreeSet<String>>,
    pub line: BTreeMap<String, usize>,
    pub rep_only: BTreeSet<String>,
}

/// The file's macro definitions.
pub fn defs(root: Node<'_>, src: &[u8], lang: Lang) -> Defs {
    let mut out = Defs::default();
    let mut rep_q = BTreeSet::new();
    let mut stack = vec![root];
    while let Some(n) = stack.pop() {
        match (lang, n.kind()) {
            (Lang::C | Lang::Cpp, "preproc_def" | "preproc_function_def") => {
                c_def(n, src, &mut out)
            }
            (Lang::Rust, "macro_definition") => rust_def(n, src, &mut out, &mut rep_q),
            _ => {}
        }
        let mut cur = n.walk();
        stack.extend(n.children(&mut cur));
    }
    out.rep_only = rep_q;
    out
}

fn text<'a>(n: Node<'_>, src: &'a [u8]) -> &'a str {
    std::str::from_utf8(&src[n.byte_range()]).unwrap_or("")
}

fn c_def(n: Node<'_>, src: &[u8], out: &mut Defs) {
    let Some(name) = n.child_by_field_name("name") else {
        return;
    };
    let Some(value) = n.child_by_field_name("value") else {
        return;
    };
    let toks = c_tokens(text(value, src));
    let row = n.start_position().row + 1;
    out.line.entry(text(name, src).to_string()).or_insert(row);
    out.tokens
        .entry(text(name, src).to_string())
        .or_default()
        .extend(toks);
}

/// The identifier tokens of a C value's raw text, strings, characters
/// and comments skipped.
pub fn c_tokens(raw: &str) -> BTreeSet<String> {
    let b = raw.as_bytes();
    let (mut i, mut out) = (0, BTreeSet::new());
    while i < b.len() {
        if let Some(next) = opaque_end(raw, i) {
            i = next;
        } else if b[i].is_ascii_alphabetic() || b[i] == b'_' {
            let s = i;
            i = word_end(b, i, b'_');
            out.insert(raw[s..i].to_string());
        } else if b[i].is_ascii_digit() {
            i = word_end(b, i, b'.');
        } else {
            i += 1;
        }
    }
    out
}

/// Where a string, character or comment starting at `i` ends; None
/// when none starts there.
fn opaque_end(raw: &str, i: usize) -> Option<usize> {
    let b = raw.as_bytes();
    if b[i] == b'"' || b[i] == b'\'' {
        Some(quoted_end(b, i))
    } else if b[i..].starts_with(b"/*") {
        Some(raw[i + 2..].find("*/").map_or(b.len(), |e| i + 2 + e + 2))
    } else if b[i..].starts_with(b"//") {
        Some(raw[i..].find('\n').map_or(b.len(), |e| i + e))
    } else {
        None
    }
}

/// The end of a run of alphanumerics, `_` and `also` from `i`.
fn word_end(b: &[u8], mut i: usize, also: u8) -> usize {
    while i < b.len() && (b[i].is_ascii_alphanumeric() || b[i] == b'_' || b[i] == also) {
        i += 1;
    }
    i
}

fn quoted_end(b: &[u8], start: usize) -> usize {
    let q = b[start];
    let mut i = start + 1;
    while i < b.len() && b[i] != q && b[i] != b'\n' {
        i += if b[i] == b'\\' { 2 } else { 1 };
    }
    (i + 1).min(b.len())
}

fn rust_def(n: Node<'_>, src: &[u8], out: &mut Defs, rep_q: &mut BTreeSet<String>) {
    let Some(name) = n.child_by_field_name("name") else {
        return;
    };
    let name = text(name, src).to_string();
    let (mut toks, mut reps) = (BTreeSet::new(), 0usize);
    let mut cur = n.walk();
    for rule in n.children(&mut cur).filter(|c| c.kind() == "macro_rule") {
        if let Some(right) = rule.child_by_field_name("right") {
            rust_leaves(right, src, &mut toks, &mut reps);
        }
    }
    if reps > 0 && !toks.contains("?") {
        rep_q.insert(name.clone());
    }
    out.line
        .entry(name.clone())
        .or_insert(n.start_position().row + 1);
    out.tokens.entry(name).or_default().extend(toks);
}

const OPAQUE: [&str; 5] = [
    "string_literal",
    "raw_string_literal",
    "char_literal",
    "line_comment",
    "block_comment",
];

fn rust_leaves(n: Node<'_>, src: &[u8], toks: &mut BTreeSet<String>, reps: &mut usize) {
    if OPAQUE.contains(&n.kind()) {
        return;
    }
    if n.child_count() == 0 {
        let t = text(n, src);
        if t == "?" && repetition_op(n, src) {
            *reps += 1;
        } else {
            toks.insert(t.to_string());
        }
        return;
    }
    let mut cur = n.walk();
    for c in n.children(&mut cur) {
        rust_leaves(c, src, toks, reps);
    }
}

/// Whether a `?` leaf closes a `$( … )` repetition (ruling R1.3):
/// directly after the group, or after one separator token after it. In
/// a repetition node the group's `)` is a leaf child of the node (a `?`
/// inside the group, after `r.get($i)`, follows a delimited tree: the
/// try operator); elsewhere the group is a delimited tree whose own
/// previous sibling is `$`.
fn repetition_op(n: Node<'_>, src: &[u8]) -> bool {
    let in_rep = n.parent().is_some_and(|p| p.kind().contains("repetition"));
    let group = |g: Node<'_>| {
        if in_rep {
            g.child_count() == 0 && text(g, src) == ")"
        } else {
            g.kind() == "token_tree" && g.prev_sibling().is_some_and(|d| text(d, src) == "$")
        }
    };
    let Some(prev) = n.prev_sibling() else {
        return false;
    };
    group(prev) || (prev.child_count() == 0 && prev.prev_sibling().is_some_and(group))
}

/// The file's jump macros: a direct jump word, or (closure) the name of
/// another jump macro of the file.
pub fn jump_set(defs: &Defs, lang: Lang) -> BTreeSet<String> {
    let w = words(lang);
    let mut jump: BTreeSet<String> = defs
        .tokens
        .iter()
        .filter(|(_, t)| t.iter().any(|x| w.contains(&x.as_str())))
        .map(|(n, _)| n.clone())
        .collect();
    loop {
        let more: Vec<String> = defs
            .tokens
            .iter()
            .filter(|(n, t)| !jump.contains(*n) && t.iter().any(|x| jump.contains(x)))
            .map(|(n, _)| n.clone())
            .collect();
        if more.is_empty() {
            return jump;
        }
        jump.extend(more);
    }
}
