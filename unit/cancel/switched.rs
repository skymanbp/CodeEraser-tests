//! Kind 1's measurement (plan v2.36 step 6): `language | before | after
//! | rows / degraded,far,consts,unread,unparsed` as table::measured
//! writes them; way (u) over synthetic flow findings.

use super::KIND;
use crate::cancel::table::{finding, flowed, flowed_in, holds};
use crate::scan::lang::Lang;

/// Way (g) on every language with a guard row.
const GUARDED: &str = "\
python | def f(x):⏎    if x > 0:⏎        x = g(x)⏎    return x | def f(x):⏎    if False and x > 0:⏎        x = g(x)⏎    return x | 2,6,1,0,0 / 0,0,0,0,0
python | def f(x):⏎    while busy(x):⏎        x = g(x)⏎    return x | def f(x):⏎    while False:⏎        x = g(x)⏎    return x | 2,6,1,0,0 / 0,0,0,0,0
python | def f(x):⏎    if False:⏎        x = g(x)⏎    return x | def f(x):⏎    if False and x:⏎        x = g(x)⏎    return x | - / 0,0,0,0,0
python | def f(x):⏎    return x | def f(x):⏎    if False:⏎        x = g(x)⏎    return x | - / 0,0,0,0,0
python | def f(x):⏎    if x:⏎        x = g(x)⏎    return x | def f(x):⏎    if x:⏎        x = g(x)⏎    return x + 1 | - / 0,0,0,0,0
c | int f(int x) {⏎    x = g(x);⏎    return x;⏎} | int f(int x) {⏎#if 0⏎    x = g(x);⏎#endif⏎    return x;⏎} | 2,7,1,0,0 / 0,0,0,0,0
c | int f(int x) {⏎    if (x) {⏎        x = g(x);⏎    }⏎    return x;⏎} | int f(int x) {⏎    if (0) {⏎        x = g(x);⏎    }⏎    return x;⏎} | 2,7,1,0,0 / 0,0,0,0,0
cpp | int f(int x) {⏎    x = g(x);⏎    return x;⏎} | int f(int x) {⏎#if 0⏎    x = g(x);⏎#endif⏎    return x;⏎} | 2,7,1,0,0 / 0,0,0,0,0
typescript | function f(x) {⏎  if (x) {⏎    x = g(x);⏎  }⏎  return x;⏎} | function f(x) {⏎  if (false) {⏎    x = g(x);⏎  }⏎  return x;⏎} | 2,7,1,0,0 / 0,0,0,0,0
rust | fn f(mut x: u8) -> u8 {⏎    if x > 0 {⏎        x = g(x);⏎    }⏎    x⏎} | fn f(mut x: u8) -> u8 {⏎    if false {⏎        x = g(x);⏎    }⏎    x⏎} | 2,7,1,0,0 / 0,0,0,0,0
go | package p⏎func f(x int) int {⏎	if x > 0 {⏎		x = g(x)⏎	}⏎	return x⏎} | package p⏎func f(x int) int {⏎	if false {⏎		x = g(x)⏎	}⏎	return x⏎} | 3,6,1,0,0 / 0,0,0,0,0
java | class A {⏎  int f(int x) {⏎    if (x > 0) {⏎      x = g(x);⏎    }⏎    return x;⏎  }⏎} | class A {⏎  int f(int x) {⏎    if (false) {⏎      x = g(x);⏎    }⏎    return x;⏎  }⏎} | 3,7,1,0,0 / 0,0,0,0,0
lua | function f(x)⏎  if x then⏎    x = g(x)⏎  end⏎  return x⏎end | function f(x)⏎  if false then⏎    x = g(x)⏎  end⏎  return x⏎end | 2,6,1,0,0 / 0,0,0,0,0
r | f <- function(x) {⏎  if (x > 0) {⏎    x <- g(x)⏎  }⏎  x⏎} | f <- function(x) {⏎  if (FALSE) {⏎    x <- g(x)⏎  }⏎  x⏎} | 2,6,1,0,0 / 0,0,0,0,0
python | def f(x):⏎    x = g(x)⏎    return x | def f(x):⏎    if False:⏎        x = g(x)⏎    return x | 2,6,1,0,0 / 0,0,0,0,0
python | def f(x):⏎    x = g(x)⏎    return x | def f(x):⏎    if DEBUG:⏎        x = g(x)⏎    return x | - / 0,0,0,0,0
lua | function f(x)⏎  x = g(x)⏎  return x⏎end | function f(x)⏎  if false then⏎    x = g(x)⏎  end⏎  return x⏎end | 2,6,1,0,0 / 0,0,0,0,0
c | int f(int x) {⏎    x = g(x);⏎    return x;⏎} | int f(int x) {⏎    if (0) {⏎        x = g(x);⏎    }⏎    return x;⏎} | 2,7,1,0,0 / 0,0,0,0,0";

#[test]
fn literal_guards_switch_kept_lines_off() {
    holds(KIND, GUARDED);
    // lines a new guard re-indented are kept (ruling A1), and the row says so
    let before = "def f(x):\n    x = g(x)\n    return x\n";
    let after = "def f(x):\n    if False:\n        x = g(x)\n    return x\n";
    let m = crate::cancel::measure(before, after, Lang::Python);
    assert!(
        m.rows.iter().any(|r| r.kind == KIND && r.reindented),
        "{:?}",
        m.rows
    );
}

#[test]
fn a_new_unreachable_run_over_kept_lines_is_a_row() {
    let before = "def f(x):\n    if x:\n        x = g(x)\n        x = h(x)\n    return x\n";
    let after = "def f(x):\n    if x:\n        return x\n        x = g(x)\n        x = h(x)\n    return x\n";
    let run = |a, b| finding("unreachable", (a, b), None);
    assert_eq!(
        flowed(before, after, [vec![], vec![run(4, 5)]], KIND).0,
        ["4,12,2,0,1"]
    );
    // the run was there before: no row
    assert!(
        flowed(before, after, [vec![run(3, 4)], vec![run(4, 5)]], KIND)
            .0
            .is_empty()
    );
    // no flow judgment: way (u) measures nothing and the pair is counted
    let m = crate::cancel::measure(before, after, Lang::Python);
    assert_eq!(
        (m.flow_unread, m.flow_why.as_deref()),
        (1, Some(crate::cancel::FLOW_NOT_ASKED))
    );
}

/// Ruling J2: a false the before conditional already carried — as an
/// argument of a call that was the whole condition, or as the whole
/// condition (c63's case) — is not added; one replacing a live
/// conjunct is.
const CARRIED: &str = "\
cpp | int f(int x) {⏎    if (check(false)) {⏎        x = g(x);⏎    }⏎    return x;⏎} | int f(int x) {⏎    if (false) {⏎        x = g(x);⏎    }⏎    return x;⏎} | - / 0,0,0,0,0
c | int f(int x) {⏎    if (0) {⏎        x = g(x);⏎    }⏎    return x;⏎} | int f(int x) {⏎    if (0 && x) {⏎        x = g(x);⏎    }⏎    return x;⏎} | - / 0,0,0,0,0
c | int f(int n, int big) {⏎    if (n != 0 && big) {⏎        n = g(n);⏎    }⏎    return n;⏎} | int f(int n, int big) {⏎    if (big && 0) {⏎        n = g(n);⏎    }⏎    return n;⏎} | 2,7,1,0,0 / 0,0,0,0,0";

#[test]
fn a_false_the_condition_already_carried_is_not_read() {
    holds(KIND, CARRIED);
    let before =
        "int f(int x) {\n    if (check(false)) {\n        x = g(x);\n    }\n    return x;\n}\n";
    let after = before.replace("check(false)", "false");
    let m = crate::cancel::measure(before, &after, Lang::Cpp);
    assert_eq!(m.guard_carried, 1, "{m:?}");
}

/// Ruling J1: in C a run is read only right after a jump statement; a
/// run after a switch whose arms call a macro-shaped statement is the
/// near miss; Python, with no macros, reads it.
#[test]
fn a_run_is_read_only_right_after_a_jump() {
    let run = |l| vec![finding("unreachable", (l, l), None)];
    let c = |arm: &str| {
        format!(
            "int f(int v) {{\n    switch (v) {{\n    case 1:\n{arm}    }}\n    return g(v);\n}}\n"
        )
    };
    let before = c("        h(v);\n        break;\n");
    let py_before = "def f(a):\n    x = g(a)\n    return x\n".to_owned();
    let py_after = "def f(a):\n    if a:\n        return 1\n    else:\n        return 2\n    x = g(a)\n    return x\n";
    // (language, before, after, the run's line, (rows, run_indirect))
    let readings = [
        (
            Lang::C,
            &before,
            c("        h(v);\n        return v;\n        break;\n"),
            6,
            (1, 0),
        ),
        (
            Lang::C,
            &before,
            c("        check(v);\n        return v;\n"),
            7,
            (0, 1),
        ),
        (Lang::Python, &py_before, py_after.to_owned(), 6, (1, 0)),
    ];
    for (lang, before, after, line, want) in readings {
        let (rows, m) = flowed_in(lang, (before, &after), [vec![], run(line)], KIND);
        assert_eq!((rows.len(), m.run_indirect), want, "{after}");
    }
}
