//! The B2 rulings of the flow-macro lane, each with its near miss: a
//! Java local named, annotated or caught to be ignored (variable flag 4)
//! and a compact constructor's components read when it completes (R9);
//! a loop target written on a synthetic first child of the loop, not on
//! the loop node the exit path passes (R10). R11, R12 and the template
//! case are in lang_b2_text.rs.

use crate::flow::lower::shape::run_table;

const TABLE: &str = r#"
java @@ catch-ignored @@ R9a: a catch parameter is ignored; a plain unused local is not
void f() {
    try { g(); } catch (Exception e) { }
    int w = 4;
}
----
s 0 -1 6 0 0
s 1 0 0 0 0
s 2 1 1 0 0
s 3 0 7 0 0
s 4 3 0 16 0
s 5 -1 1 0 0
v 0 3 4 e
v 1 5 0 w
x 3 0 1
x 5 1 1
====
java @@ prefix-ignored @@ R9b: a local opening with unused or ignored is ignored; one only holding the word is not
void f() {
    int unused1 = 1;
    int ignoredX = 2;
    int notUnused = 3;
}
----
s 0 -1 1 0 0
s 1 -1 1 0 0
s 2 -1 1 0 0
v 0 0 4 unused1
v 1 1 4 ignoredX
v 2 2 0 notUnused
x 0 0 1
x 1 1 1
x 2 2 1
====
java @@ annotation-ignored @@ R9c: a local under @SuppressWarnings("unused") is ignored; under another warning it is not
void f() {
    @SuppressWarnings("unused") int z = 3;
    @SuppressWarnings("rawtypes") int y = 4;
}
----
s 0 -1 1 0 0
s 1 -1 1 0 0
v 0 0 4 z
v 1 1 0 y
x 0 0 1
x 1 1 1
====
java @@ compact-exit @@ R9d: a compact constructor reads its components when it completes, after the body's stores
record R(String s, int n) {
    R {
        s = "x" + s;
        n = 1;
        n = 2;
    }
}
----
s 0 -1 1 0 0
s 1 -1 1 0 0
s 2 -1 1 0 0
s 3 -1 1 0 0
v 0 -1 1 s
v 1 -1 1 n
x 0 0 0
x 0 0 1
x 1 1 1
x 2 1 1
x 3 0 0
x 3 1 0
====
java @@ compact-throw @@ R9d near miss: a body ending other than in a plain statement may never complete; no exit statement, the components address-taken
record T(String s) {
    T {
        throw new IllegalStateException();
    }
}
----
s 0 -1 10 0 0
v 0 -1 9 s
====
py @@ target-existing @@ R10: the target is written on the loop's synthetic first child; the loop node keeps the head's reads
def f(xs):
    x = None
    for x in xs:
        pass
    return x
----
s 0 -1 1 0 0
s 1 -1 3 0 0
s 2 1 1 0 0
s 3 1 0 0 0
s 4 3 1 0 0
s 5 -1 9 0 0
v 0 -1 1 xs
v 1 0 0 x
x 0 1 1
x 1 0 0
x 2 1 1
x 5 1 0
====
go @@ target-range @@ R10: a range target assigned with `=` written per round
func f(m map[string]bool) bool {
	isSet := false
	for _, isSet = range m {
	}
	return isSet
}
----
s 0 -1 1 0 0
s 1 -1 3 0 0
s 2 1 1 0 0
s 3 1 0 16 0
s 4 -1 9 0 0
v 0 -1 1 m
v 1 0 0 isSet
x 0 1 1
x 1 0 0
x 2 1 1
x 4 1 0
====
go @@ target-index @@ R10: a range index assigned with `=` written per round
func g(xs []int) int {
	i := -1
	for i = range xs {
	}
	return i
}
----
s 0 -1 1 0 0
s 1 -1 3 0 0
s 2 1 1 0 0
s 3 1 0 16 0
s 4 -1 9 0 0
v 0 -1 1 xs
v 1 0 0 i
x 0 1 1
x 1 0 0
x 2 1 1
x 4 1 0
====
ts @@ target-of @@ R10: a for-of target written per round
function f(xs: number[]): number {
  let x = 0;
  for (x of xs) {
  }
  return x;
}
----
s 0 -1 1 0 0
s 1 -1 3 0 0
s 2 1 1 0 0
s 3 1 0 16 0
s 4 -1 9 0 0
v 0 -1 1 xs
v 1 0 0 x
x 0 1 1
x 1 0 0
x 2 1 1
x 4 1 0
====
R @@ target-in @@ R10: a for-in target written per round
f <- function(xs) {
  x <- 0
  for (x in xs) {
  }
  x
}
----
s 0 -1 1 0 0
s 1 -1 3 0 0
s 2 1 1 0 0
s 3 1 0 16 0
s 4 -1 1 0 0
v 0 -1 1 xs
v 1 0 0 x
x 0 1 1
x 1 0 0
x 2 1 1
x 4 1 0
====
c @@ for-init @@ R10 near miss: a C for initializer runs once, before the loop, unconditionally
int f(int n) {
    int i = 5;
    for (i = 0; i < n; i++) {
    }
    return i;
}
----
s 0 -1 1 0 0
s 1 -1 1 0 0
s 2 -1 3 0 0
s 3 2 0 16 0
s 4 2 14 32 0
s 5 4 1 0 0
s 6 -1 9 0 0
v 0 -1 1 n
v 1 0 0 i
x 0 1 1
x 1 1 1
x 2 1 0
x 2 0 0
x 5 1 2
x 6 1 0
"#;

#[test]
fn b2_rules_lower_as_the_table_says() {
    run_table(TABLE);
}
