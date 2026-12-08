use super::*;

fn roles(lang: Lang, text: &str) -> Roles {
    let tree = crate::scan::ast::parse_lang(text, lang).expect("parses");
    Roles::of(tree.root_node(), text, lang)
}

/// A code line counts the leaves that start on it; a line comment that
/// swallows its newline covers its own line only; a block comment's
/// lines are inert, a blank line is neither.
#[test]
fn rust_lines_take_their_roles() {
    let r = roles(
        Lang::Rust,
        "fn f(x: u8) -> u8 {\n    // note\n    x + 1\n\n    /* let y = x;\n    y */\n}\n",
    );
    assert_eq!(r.code, vec![10, 0, 3, 0, 0, 0, 1]);
    let inert: Vec<bool> = (0..7).map(|l| r.is_inert(l)).collect();
    assert_eq!(inert, vec![false, true, false, false, true, true, false]);
    assert!(r.in_comment(4) && !r.in_comment(2));
}

/// Python: a bare string statement is inert (a docstring too), a string
/// that is part of an expression is code.
#[test]
fn python_bare_strings_are_inert() {
    let r = roles(
        Lang::Python,
        "def f(x):\n    \"\"\"doc\"\"\"\n    y = \"s\"\n    \"\"\"\n    z = x\n    \"\"\"\n    return y\n",
    );
    let inert: Vec<bool> = (0..7).map(|l| r.is_inert(l)).collect();
    assert_eq!(inert, vec![false, true, false, true, true, true, false]);
    assert!(r.is_code(2) && !r.in_comment(4));
}

/// A body's code leaves leave its comments and inert strings out.
#[test]
fn code_leaves_skip_comments_and_inert_strings() {
    let text = "def f(x):\n    \"\"\"doc\"\"\"\n    # note\n    return x\n";
    let tree = crate::scan::ast::parse_lang(text, Lang::Python).expect("parses");
    let unit = tree.root_node().named_child(0).expect("the def");
    let body = unit.child_by_field_name("body").expect("a body");
    assert_eq!(code_leaves(body, Lang::Python), 2);
}
