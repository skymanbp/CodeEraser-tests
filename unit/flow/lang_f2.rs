//! Node F2 of the flow-macro lane (BRIEF 14.3), lowered: S1, the
//! statements that stand for no source text carry flag 32 (a post-test
//! loop's exit break, its test on a constant that never leaves, every
//! label the lowering makes) while a post-test loop's test on a real
//! condition is an if with the condition's own text; S2, a number
//! literal is true only when its whole text is ASCII digits with one not
//! `0`, zero only when every character is `0`, anything else general.

use crate::flow::lower::shape::run_table;
use crate::flow::lower::{Lang, lower_file};
use std::path::Path;

const TABLE: &str = r#"
c @@ always-leaves @@ S1: `while (0)` is the exit itself, a synthetic break under the synthetic continue label
int f(void) {
    do {
        g();
    } while (0);
    return 0;
}
----
s 0 -1 3 2 0
s 1 0 0 0 0
s 2 1 1 0 0
s 3 0 14 32 0
s 4 3 11 32 0
s 5 -1 9 0 0
====
c @@ never-leaves @@ S1: `while (1)` is a synthetic statement holding no exit; the loop never leaves
int f(void) {
    do {
        g();
    } while (1);
}
----
s 0 -1 3 2 0
s 1 0 0 0 0
s 2 1 1 0 0
s 3 0 14 32 0
s 4 3 1 32 0
====
c @@ general-test @@ S1 near miss: a real condition is an unflagged if; only its exit break is synthetic
int f(int k) {
    do {
        k--;
    } while (k > 0);
    return k;
}
----
s 0 -1 3 2 0
s 1 0 0 0 0
s 2 1 1 0 0
s 3 0 14 32 0
s 4 3 2 0 0
s 5 4 11 32 0
s 6 -1 9 0 0
v 0 -1 1 k
x 2 0 2
x 4 0 0
x 6 0 0
====
c @@ leading-zeros @@ S2: `007` is plain digits with one not `0`: true, the loop infinite
int f(void) {
    while (007) {
        g();
    }
}
----
s 0 -1 3 2 0
s 1 0 0 0 0
s 2 1 1 0 0
====
c @@ suffixed-one @@ S2 near miss: `1u` is no plain digits: the loop is not infinite
int f(void) {
    while (1u) {
        g();
    }
    return 0;
}
----
s 0 -1 3 0 0
s 1 0 0 0 0
s 2 1 1 0 0
s 3 -1 9 0 0
====
c @@ zero-exponent @@ S2: `0e5` is neither zero nor true: the general test, an if
int f(void) {
    do {
        g();
    } while (0e5);
    return 0;
}
----
s 0 -1 3 2 0
s 1 0 0 0 0
s 2 1 1 0 0
s 3 0 14 32 0
s 4 3 2 0 0
s 5 4 11 32 0
s 6 -1 9 0 0
"#;

#[test]
fn f2_synthetic_flags_and_number_truth_lower_as_the_table_says() {
    run_table(TABLE);
}

/// A post-test loop's test on a real condition carries the condition's
/// own first line as its text, so a finding or a question shows it; on
/// a constant it is synthetic.
#[test]
fn f2_a_post_test_condition_is_its_own_text() {
    let texts = |ext: &str, src: &str| -> Vec<String> {
        let lang = Lang::from_path(Path::new(&format!("x.{ext}"))).expect("a language");
        let lowered = lower_file(src, lang).expect("a flow language");
        lowered.units[0].legend.stmt_text.clone()
    };
    let c = texts(
        "c",
        "int f(int k) {\n    do {\n        k--;\n    } while (k > 0);\n    return k;\n}\n",
    );
    assert!(c.iter().any(|t| t == "(k > 0)"), "{c:?}");
    assert!(!c.iter().any(|t| t == "<synthetic:test>"), "{c:?}");
    let lua = texts(
        "lua",
        "local function f(k)\n  repeat\n    k = k - 1\n  until k == 0\n  return k\nend\n",
    );
    assert!(lua.iter().any(|t| t == "k == 0"), "{lua:?}");
    let constant = texts(
        "c",
        "int f(void) {\n    do {\n        g();\n    } while (1);\n}\n",
    );
    assert!(
        constant.iter().any(|t| t == "<synthetic:test>"),
        "{constant:?}"
    );
}
