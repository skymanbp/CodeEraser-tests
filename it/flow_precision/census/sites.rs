//! F2's invocation places: where a language invokes a macro by name.
//! C / C++: an identifier that is a call's callee, or the whole of an
//! expression statement; Rust: a macro invocation's name (a path's
//! last segment).

use codeeraser::scan::lang::Lang;
use tree_sitter::Node;

/// One invocation: the name and the byte where it starts.
pub struct Site {
    pub name: String,
    pub byte: usize,
}

/// Every invocation place of the file.
pub fn sites(root: Node<'_>, src: &[u8], lang: Lang) -> Vec<Site> {
    let mut out = Vec::new();
    let mut stack = vec![root];
    while let Some(n) = stack.pop() {
        if let Some(id) = invoked(n, lang) {
            let name = std::str::from_utf8(&src[id.byte_range()]).unwrap_or("");
            out.push(Site {
                name: name.to_string(),
                byte: id.start_byte(),
            });
        }
        let mut cur = n.walk();
        stack.extend(n.children(&mut cur));
    }
    out
}

fn invoked<'t>(n: Node<'t>, lang: Lang) -> Option<Node<'t>> {
    match (lang, n.kind()) {
        (Lang::C | Lang::Cpp, "call_expression") => n
            .child_by_field_name("function")
            .filter(|f| f.kind() == "identifier"),
        (Lang::C | Lang::Cpp, "expression_statement") => {
            let only = (n.named_child_count() == 1)
                .then(|| n.named_child(0))
                .flatten()?;
            (only.kind() == "identifier").then_some(only)
        }
        (Lang::Rust, "macro_invocation") => {
            let m = n.child_by_field_name("macro")?;
            match m.kind() {
                "identifier" => Some(m),
                "scoped_identifier" => m.child_by_field_name("name"),
                _ => None,
            }
        }
        _ => None,
    }
}
