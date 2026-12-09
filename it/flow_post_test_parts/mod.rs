//! The tables of it/flow_post_test.rs: R14 in the C family (c.rs) and
//! in Java, TypeScript, TSX and Lua (managed.rs); node F2's S1 / S2
//! (synthetic.rs); R15 below.

mod c;
mod managed;
mod synthetic;

pub(crate) use c::C_FAMILY;
pub(crate) use managed::MANAGED;
pub(crate) use synthetic::SYNTHETIC_TRUTH;

/// R15: a GNU statement expression makes its unit dynamic, so its
/// unit holds no finding; a plain parenthesized expression is judged;
/// one inside a lambda leaves the outer unit judged.
pub(crate) const STATEMENT_EXPRS: &str = r#"
c @@ statement-expr @@ R15: the unit holding a statement expression is dynamic: no finding
int f(int x) {
    int y = ({ x = g(); });
    return y;
}
----
====
c @@ statement-expr-near @@ R15 near miss: a plain parenthesized expression leaves the unit judged: its dead store found
int f(int x) {
    int y = (x + 1);
    x = 2;
    return y;
}
----
dead_store 3 x
====
cpp @@ statement-expr-lambda @@ R15 near miss: a statement expression inside a lambda leaves the outer unit judged
int f(int v) {
    int t = 0;
    auto h = [&]() { return ({ v + 1; }); };
    return h();
}
----
unused_local 2 t
"#;
