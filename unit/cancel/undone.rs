//! Kind 3 way (c) (plan v2.36 step 6): every `calls` and `augmented`
//! row proven on its grammar — `language | before | after | rows /
//! degraded,far,consts,unread,unparsed` — and the near miss a statement
//! between leaves (ruling C5).

use crate::cancel::inverse::KIND;
use crate::cancel::table::holds;

const PAIRS: &str = "\
python | def f(x, d):⏎    x += d⏎    return x | def f(x, d):⏎    x += d⏎    x -= d⏎    return x | 2,3,1,1,1 / 0,0,0,0,0
python | def f(xs, d):⏎    return xs | def f(xs, d):⏎    xs.append(d)⏎    xs.remove(d)⏎    return xs | 2,6,0,2,1 / 0,0,0,0,0
python | def f(xs, d):⏎    return xs | def f(xs, d):⏎    xs.add(d)⏎    xs.discard(d)⏎    return xs | 2,6,0,2,1 / 0,0,0,0,0
python | def f(xs, ys, d):⏎    return xs | def f(xs, ys, d):⏎    xs.append(d)⏎    ys.remove(d)⏎    return xs | - / 0,0,0,0,0
python | def f(xs, d):⏎    return xs | def f(xs, d):⏎    xs.append(d)⏎    xs.remove(e)⏎    return xs | - / 0,0,0,0,0
typescript | function f(xs, d) {⏎  return xs;⏎} | function f(xs, d) {⏎  xs.push(d);⏎  xs.pop();⏎  return xs;⏎} | 2,7,0,2,1 / 0,0,0,0,0
typescript | function f(x, d) {⏎  x += d;⏎  return x;⏎} | function f(x, d) {⏎  x += d;⏎  x -= d;⏎  return x;⏎} | 2,4,1,1,1 / 0,0,0,0,0
rust | fn f(xs: &mut Vec<u8>, d: u8) {⏎    g(xs);⏎} | fn f(xs: &mut Vec<u8>, d: u8) {⏎    xs.push(d);⏎    xs.pop();⏎    g(xs);⏎} | 2,7,0,2,1 / 0,0,0,0,0
rust | fn f(mut x: u8, d: u8) -> u8 {⏎    x += d;⏎    x⏎} | fn f(mut x: u8, d: u8) -> u8 {⏎    x += d;⏎    x -= d;⏎    x⏎} | 2,4,1,1,1 / 0,0,0,0,0
go | package p⏎func f(x, d int) int {⏎	x += d⏎	return x⏎} | package p⏎func f(x, d int) int {⏎	x += d⏎	x -= d⏎	return x⏎} | 3,3,1,1,1 / 0,0,0,0,0
c | int f(int x, int d) {⏎    x += d;⏎    return x;⏎} | int f(int x, int d) {⏎    x += d;⏎    x -= d;⏎    return x;⏎} | 2,4,1,1,1 / 0,0,0,0,0
cpp | void f(V& xs, int d) {⏎    g(xs);⏎} | void f(V& xs, int d) {⏎    xs.push(d);⏎    xs.pop();⏎    g(xs);⏎} | 2,7,0,2,1 / 0,0,0,0,0
cpp | void f(V& xs, int d) {⏎    g(xs);⏎} | void f(V& xs, int d) {⏎    xs.push_back(d);⏎    xs.pop_back();⏎    g(xs);⏎} | 2,7,0,2,1 / 0,0,0,0,0
java | class A {⏎  void f(java.util.List<Integer> xs, Integer d) {⏎    g(xs);⏎  }⏎} | class A {⏎  void f(java.util.List<Integer> xs, Integer d) {⏎    xs.add(d);⏎    xs.remove(d);⏎    g(xs);⏎  }⏎} | 3,7,0,2,1 / 0,0,0,0,0
java | class A {⏎  int f(int x, int d) {⏎    x += d;⏎    return x;⏎  }⏎} | class A {⏎  int f(int x, int d) {⏎    x += d;⏎    x -= d;⏎    return x;⏎  }⏎} | 3,4,1,1,1 / 0,0,0,0,0";

#[test]
fn a_statement_undone_by_its_inverse_is_a_row() {
    holds(KIND, PAIRS);
}

#[test]
fn a_statement_between_breaks_the_pair() {
    let before = "def f(x, d):\n    x += d\n    return x\n";
    let after = "def f(x, d):\n    x += d\n    print(x)\n    x -= d\n    return x\n";
    let (rows, m) = crate::cancel::table::flowed(before, after, [vec![], vec![]], KIND);
    assert_eq!((rows.len(), m.pair_apart), (0, 1));
}

/// Ruling C5: the partner is the next statement, comments aside; a
/// pair under a parse error is not read (ruling C6).
#[test]
fn the_partner_is_the_next_statement() {
    let before = "def f(x, d):\n    x += d\n    return x\n";
    let measured = |after: &str| {
        let (rows, m) = crate::cancel::table::flowed(before, after, [vec![], vec![]], KIND);
        (rows.len(), m.pair_apart, m.unparsed)
    };
    let next = "def f(x, d):\n    x += d\n    # undo\n    x -= d\n    return x\n";
    assert_eq!(measured(next), (1, 0, 0));
    let apart = "def f(x, d):\n    x += d\n    y = 1\n    x -= d\n    return x\n";
    assert_eq!(measured(apart), (0, 1, 0));
    let broken = "def f(x, d):\n    x += d\n    x -= d )\n    return x\n";
    assert_eq!(measured(broken).0, 0);
}
