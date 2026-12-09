//! One file's tree read for the census, per extracted unit (the
//! innermost unit holding the node): the macro names it invokes (F2,
//! sites.rs), ruling R3's call arguments and ruling R2's template
//! argument spellings. Predicates over the tree only, modelled before
//! any product change.
//!
//! R3 (C, C++): a call whose argument (a) is or holds a statement, or
//! (b) holds an assignment or an increment / decrement. Read without
//! entering a lambda's body; whether entering it would flag the unit
//! too is kept apart (`a_lambda`, `b_lambda`), since a function takes a
//! lambda. R2 (C++): every identifier or type identifier inside a
//! template argument list.

use super::sites::sites;
use codeeraser::scan::lang::Lang;
use std::collections::{BTreeMap, BTreeSet};
use tree_sitter::Node;

/// R3's flags of one unit.
#[derive(Default, Clone, Copy)]
pub struct R3 {
    pub a: bool,
    pub b: bool,
    pub a_lambda: bool,
    pub b_lambda: bool,
}

/// One file's readings by unit nth.
#[derive(Default)]
pub struct Reading {
    pub invoked: BTreeMap<usize, BTreeSet<String>>,
    pub r3: BTreeMap<usize, R3>,
    pub r2: BTreeMap<usize, BTreeSet<String>>,
}

/// The file read.
pub fn reading(text: &str, lang: Lang) -> Reading {
    let tree = codeeraser::scan::ast::parse_lang(text, lang).expect("parses");
    let (root, src) = (tree.root_node(), text.as_bytes());
    let spec = codeeraser::scan::spec::spec(lang);
    let units = codeeraser::scan::functions::extract(root, src, spec);
    let spans: Vec<(usize, usize)> = units
        .iter()
        .map(|u| (u.node.start_byte(), u.node.end_byte()))
        .collect();
    let inner = |byte: usize| {
        (0..spans.len())
            .filter(|&i| spans[i].0 <= byte && byte < spans[i].1)
            .min_by_key(|&i| spans[i].1 - spans[i].0)
    };
    let mut out = Reading::default();
    for s in sites(root, src, lang) {
        if let Some(i) = inner(s.byte) {
            out.invoked.entry(i).or_default().insert(s.name);
        }
    }
    if matches!(lang, Lang::C | Lang::Cpp) {
        each(root, &mut |n| node_rules(n, src, lang, &inner, &mut out));
    }
    out
}

fn each<'t>(root: Node<'t>, f: &mut dyn FnMut(Node<'t>)) {
    let mut stack = vec![root];
    while let Some(n) = stack.pop() {
        f(n);
        let mut cur = n.walk();
        stack.extend(n.children(&mut cur));
    }
}

fn node_rules(
    n: Node<'_>,
    src: &[u8],
    lang: Lang,
    inner: &dyn Fn(usize) -> Option<usize>,
    out: &mut Reading,
) {
    let Some(unit) = inner(n.start_byte()) else {
        return;
    };
    match n.kind() {
        "call_expression" => {
            let flags = r3_of(n);
            let slot = out.r3.entry(unit).or_default();
            slot.a |= flags.a;
            slot.b |= flags.b;
            slot.a_lambda |= flags.a_lambda;
            slot.b_lambda |= flags.b_lambda;
        }
        "template_argument_list" if lang == Lang::Cpp => {
            let names = out.r2.entry(unit).or_default();
            each(n, &mut |leaf| {
                if matches!(leaf.kind(), "identifier" | "type_identifier") {
                    let t = std::str::from_utf8(&src[leaf.byte_range()]).unwrap_or("");
                    names.insert(t.to_string());
                }
            });
        }
        _ => {}
    }
}

fn is_statement(kind: &str) -> bool {
    kind.ends_with("_statement") || kind == "declaration"
}

fn is_write(kind: &str) -> bool {
    matches!(kind, "assignment_expression" | "update_expression")
}

/// (holds a statement, holds a write) below `n`, `n` included; a
/// lambda's body entered only when `lambdas`.
fn holds(n: Node<'_>, lambdas: bool) -> (bool, bool) {
    let (mut stmt, mut write) = (false, false);
    let mut stack = vec![n];
    while let Some(m) = stack.pop() {
        stmt |= is_statement(m.kind());
        write |= is_write(m.kind());
        if lambdas || m.kind() != "lambda_expression" {
            let mut cur = m.walk();
            stack.extend(m.children(&mut cur));
        }
    }
    (stmt, write)
}

/// R3's flags of one call.
fn r3_of(call: Node<'_>) -> R3 {
    let mut out = R3::default();
    let Some(args) = call.child_by_field_name("arguments") else {
        return out;
    };
    let mut cur = args.walk();
    for arg in args.named_children(&mut cur) {
        let (s, w) = holds(arg, false);
        let (sl, wl) = holds(arg, true);
        out.a |= s;
        out.b |= w;
        out.a_lambda |= sl && !s;
        out.b_lambda |= wl && !w;
    }
    out
}
