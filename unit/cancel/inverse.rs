//! Kind 3 way (a) (plan v2.36 step 6): every `additive` row proven on
//! its grammar — `language | before | after | rows /
//! degraded,far,consts,unread,unparsed`.

use crate::cancel::inverse::KIND;
use crate::cancel::table::holds;
use crate::scan::lang::Lang;

const SUMS: &str = "\
python | def f(a, b):⏎    return a | def f(a, b):⏎    return a + b - b | 2,1,0,2,0 / 0,0,0,0,0
python | def f(a, b):⏎    return a + b - b | def f(a, b):⏎        return a + b - b | - / 0,0,0,0,0
python | def f(a, b):⏎    return a | def f(a, b):⏎    return a - b * 2 + b * 2 | 2,3,0,2,0 / 0,0,0,0,0
python | def f(a, b):⏎    return a | def f(a, b):⏎    return a * b / b | - / 0,0,0,0,0
python | def f(a, b):⏎    return a | def f(a, b):⏎    return a + b - c | - / 0,0,0,0,0
typescript | function f(a, b) {⏎  return a;⏎} | function f(a, b) {⏎  return a + b - b;⏎} | 2,1,0,2,0 / 0,0,0,0,0
rust | fn f(a: u8, b: u8) -> u8 {⏎    a⏎} | fn f(a: u8, b: u8) -> u8 {⏎    a + b - b⏎} | 2,1,0,2,0 / 0,0,0,0,0
go | package p⏎func f(a, b int) int {⏎	return a⏎} | package p⏎func f(a, b int) int {⏎	return a + b - b⏎} | 3,1,0,2,0 / 0,0,0,0,0
c | int f(int a, int b) {⏎    return a;⏎} | int f(int a, int b) {⏎    return a + b - b;⏎} | 2,1,0,2,0 / 0,0,0,0,0
cpp | int f(int a, int b) {⏎    return a;⏎} | int f(int a, int b) {⏎    return a + b - b;⏎} | 2,1,0,2,0 / 0,0,0,0,0
java | class A {⏎  int f(int a, int b) {⏎    return a;⏎  }⏎} | class A {⏎  int f(int a, int b) {⏎    return a + b - b;⏎  }⏎} | 3,1,0,2,0 / 0,0,0,0,0
lua | function f(a, b)⏎  return a⏎end | function f(a, b)⏎  return a + b - b⏎end | 2,1,0,2,0 / 0,0,0,0,0
r | f <- function(a, b) {⏎  a⏎} | f <- function(a, b) {⏎  a + b - b⏎} | 2,1,0,2,0 / 0,0,0,0,0
python | def f(x, d):⏎    return x + d - d⏎⏎def g(x, d):⏎    return x | def f(x, d):⏎    return x + d - d⏎⏎def g(x, d):⏎    return x + d - d | 5,1,0,2,0 / 0,0,0,0,0
python | def f(x, d):⏎    return x + d - d⏎⏎def g(x, d):⏎    return x | def f(x, d):⏎    return x⏎⏎def g(x, d):⏎    return x + d - d | - / 0,0,0,0,0";

#[test]
fn a_sum_adding_and_subtracting_a_term_is_a_row() {
    holds(KIND, SUMS);
}

/// Rulings C1-C3 and C6 of step 6: a term with no name, a term holding a
/// call, a sum under an operand never evaluated, a sum under a parse
/// error and (ruling L1) a sum of exactly the cancelling pair are not read (every `call_nodes` row proven on its grammar);
/// a named term beside them still is.
const TERMS: &str = "\
python | def f(start, pad):⏎    return start | def f(start, pad):⏎    return start - pad + pad | 2,1,0,2,0 / 0,0,0,0,0
python | def f(row, n):⏎    return row | def f(row, n):⏎    return row + 1 + n - 1 | - / 0,0,0,0,0
python | def f(row, n):⏎    return row | def f(row, n):⏎    return row + 1 + n - n - 1 | 2,1,0,2,0 / 0,0,0,0,0
python | def f(a):⏎    return a | def f(a):⏎    return a + g() - g() | - / 0,0,0,0,0
python | def f(a, b):⏎    return a | def f(a, b):⏎    return a + b - b ? | - / 0,0,0,0,1
typescript | function f(a) {⏎  return a;⏎} | function f(a) {⏎  return a + g(a) - g(a);⏎} | - / 0,0,0,0,0
typescript | function f(a) {⏎  return a;⏎} | function f(a) {⏎  return a + new G() - new G();⏎} | - / 0,0,0,0,0
rust | fn f(a: u8) -> u8 {⏎    a⏎} | fn f(a: u8) -> u8 {⏎    a + g(a) - g(a)⏎} | - / 0,0,0,0,0
rust | fn f(a: u8) -> u8 {⏎    a⏎} | fn f(a: u8) -> u8 {⏎    a + m!(a) - m!(a)⏎} | - / 0,0,0,0,0
go | package p⏎func f(a int) int {⏎	return a⏎} | package p⏎func f(a int) int {⏎	return a + g(a) - g(a)⏎} | - / 0,0,0,0,0
c | int f(int a) {⏎    return a;⏎} | int f(int a) {⏎    return a + g(a) - g(a);⏎} | - / 0,0,0,0,0
cpp | int f(int* p) {⏎    return 0;⏎} | int f(int* p) {⏎    decltype(p - p) d = 0;⏎    return d;⏎} | - / 0,0,0,0,0
cpp | int f(int a) {⏎    return 0;⏎} | int f(int a) {⏎    return sizeof(a) - sizeof(a);⏎} | - / 0,0,0,0,0
cpp | int f(int a, int n) {⏎    return 0;⏎} | int f(int a, int n) {⏎    return n + sizeof(a) - sizeof(a);⏎} | 2,4,0,2,0 / 0,0,0,0,0
c | int f(int a) {⏎    return 0;⏎} | int f(int a) {⏎    return a + sizeof(int) - sizeof(int);⏎} | - / 0,0,0,0,0
java | class A {⏎  int f(int a) {⏎    return a;⏎  }⏎} | class A {⏎  int f(int a) {⏎    return a + g(a) - g(a);⏎  }⏎} | - / 0,0,0,0,0
lua | function f(a)⏎  return a⏎end | function f(a)⏎  return a + g(a) - g(a)⏎end | - / 0,0,0,0,0
r | f <- function(a) {⏎  a⏎} | f <- function(a) {⏎  a + g(a) - g(a)⏎} | - / 0,0,0,0,0
python | def f(a):⏎    x = a⏎    return x | def f(a):⏎    x = a - a⏎    return x | - / 0,0,0,0,0
python | def f(base, pad):⏎    x = base⏎    return x | def f(base, pad):⏎    x = base - pad + pad⏎    return x | 2,1,0,2,0 / 0,0,0,0,0";

#[test]
fn a_term_with_no_name_or_a_call_is_not_read() {
    holds(KIND, TERMS);
    let near = |before: &str, after: &str, lang| {
        let m = crate::cancel::measure(before, after, lang);
        [m.literal_term, m.call_term, m.unevaluated]
    };
    let py = |body: &str| format!("def f(row, n):\n    return {body}\n");
    let base = py("row");
    assert_eq!(near(&base, &py("row + 1 + n - 1"), Lang::Python), [1, 0, 0]);
    assert_eq!(near(&base, &py("row + g() - g()"), Lang::Python), [0, 1, 0]);
    let cpp = |body: &str| format!("int f(int* p) {{\n    {body}\n    return 0;\n}}\n");
    let decl = cpp("decltype(p - p) d = 0;");
    assert_eq!(near(&cpp(";"), &decl, Lang::Cpp), [0, 0, 1]);
    let bare = crate::cancel::measure(&base, &py("row - row"), Lang::Python);
    assert_eq!((bare.bare_difference, bare.rows.len()), (1, 0));
}
