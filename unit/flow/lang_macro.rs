//! Macros a file hides jumps or statements in, lowered as the table says
//! (the flow-macro lane, F1 / F2 and R3): a unit invoking a jump macro of
//! its own file is dynamic (statement flag 8), a call taking a statement
//! argument is dynamic, a name written in a call's argument list is
//! address-taken (variable flag 8); a GNU statement expression makes
//! its unit dynamic (R15). Each rule with its near miss.

use crate::flow::lower::shape::run_table;

const TABLE: &str = r#"
c @@ jump-macro @@ F1 / F2: a function-like macro whose body breaks, invoked in a switch arm: the unit is dynamic
#define CHECK(r) { if ((r) < 0) break; }
int f(int op) {
    switch (op) {
    case 1:
        CHECK(op);
        return 1;
    }
    return 0;
}
----
s 0 -1 4 0 0
s 1 0 5 4 0
s 2 1 1 8 0
s 3 1 9 0 0
s 4 -1 9 0 0
v 0 -1 1 op
x 0 0 0
x 2 0 0
====
c @@ jump-macro-near @@ F1 near miss: a macro holding `break` only in a string, and one holding `throw` (no C jump word): judged
#define SAY(s) puts("break")
#define RAISE(e) throw e
int f(int op) {
    SAY(op);
    RAISE(op);
    return op;
}
----
s 0 -1 1 0 0
s 1 -1 1 0 0
s 2 -1 9 0 0
v 0 -1 1 op
x 0 0 0
x 1 0 0
x 2 0 0
====
c @@ jump-macro-bare @@ F1 / F2: an object-like macro naming another jump macro, invoked as a bare statement: the unit is dynamic
#define LEAVE goto out
#define NEXT LEAVE
int f(int n) {
    while (n) {
        NEXT;
    }
out:
    return n;
}
----
s 0 -1 3 0 0
s 1 0 0 0 0
s 2 1 1 8 0
s 3 -1 14 0 0
s 4 3 9 0 0
v 0 -1 1 n
x 0 0 0
x 4 0 0
====
cpp @@ jump-macro-throw @@ F1 (C++): `throw` is a C++ jump word: the unit is dynamic
#define REQUIRE(c) if (!(c)) throw 1
int f(int n) {
    REQUIRE(n > 0);
    return n;
}
----
s 0 -1 1 8 0
s 1 -1 9 0 0
v 0 -1 1 n
x 0 0 0
x 1 0 0
====
rs @@ jump-macro-rust @@ F1 / F2 (Rust): a macro_rules! whose transcriber returns: the invoking unit is dynamic
macro_rules! bail {
    ($e:expr) => { if $e { return 0; } };
}
fn f(v: i32) -> i32 {
    bail!(v < 0);
    v
}
----
s 0 -1 1 8 0
s 1 -1 1 0 0
v 0 -1 1 v
x 0 0 0
x 1 0 0
====
rs @@ jump-macro-rust-near @@ F1 near miss: a `?` after a `$( … )` group repeats it: judged
macro_rules! list {
    ($($t:expr),* $(,)?) => { vec![$($t),*] };
}
fn f(v: i32) -> Vec<i32> {
    list![v]
}
----
s 0 -1 1 0 0
v 0 -1 1 v
x 0 0 0
====
c @@ jump-macro-argument @@ F2 near miss: a jump macro's name passed as a call's argument is no invocation: judged
#define LEAVE goto out
int f(int n) {
    g(LEAVE);
out:
    return n;
}
----
s 0 -1 1 0 0
s 1 -1 14 0 0
s 2 1 9 0 0
v 0 -1 1 n
x 2 0 0
====
cpp @@ jump-macro-lambda @@ F2 near miss: a jump macro invoked inside a lambda is the lambda's own: the outer unit is judged
#define CHECK(r) { if ((r) < 0) return; }
int f(int n) {
    auto l = [&] { CHECK(n); };
    l();
    return n;
}
----
s 0 -1 1 0 0
s 1 -1 1 0 0
s 2 -1 9 0 0
v 0 -1 3 n
v 1 0 8 l
x 0 1 1
x 1 1 0
x 2 0 0
====
c @@ statement-arg @@ R3a: a statement among a call's arguments: the unit is dynamic
int f(int y) {
    RUN(stderr, { y = 1; });
    return y;
}
----
s 0 -1 1 8 0
s 1 -1 9 0 0
v 0 -1 9 y
x 0 0 1
x 1 0 0
====
c @@ statement-arg-near @@ R3a near miss: an expression argument: judged
int f(int n) {
    g(n + 1);
    return n;
}
----
s 0 -1 1 0 0
s 1 -1 9 0 0
v 0 -1 1 n
x 0 0 0
x 1 0 0
====
c @@ write-arg @@ R3b: a name written in a call's argument list is address-taken; written outside one it is not
int f(int v) {
    char *out = 0;
    char *keep = 0;
    EXPECT(out = v);
    keep = v;
    return 0;
}
----
s 0 -1 1 0 0
s 1 -1 1 0 0
s 2 -1 1 0 0
s 3 -1 1 0 0
s 4 -1 9 0 0
v 0 -1 1 v
v 1 0 8 out
v 2 1 0 keep
x 0 1 1
x 1 2 1
x 2 0 0
x 2 1 1
x 2 1 0
x 3 0 0
x 3 2 1
====
cpp @@ write-arg-lambda @@ R3a / R3b near miss: a lambda argument's statements and writes are its own: judged, no mark
int f(int v) {
    int t = 0;
    apply([&](int x) { t = x; return x; });
    return v;
}
----
s 0 -1 1 0 0
s 1 -1 1 0 0
s 2 -1 9 0 0
v 0 -1 1 v
v 1 0 2 t
x 0 1 1
x 2 0 0
====
c @@ statement-expr @@ R15: a GNU statement expression holds a statement: the unit is dynamic
int f(int x) {
    int y = ({ x = g(); });
    return y;
}
----
s 0 -1 1 8 0
s 1 -1 9 0 0
v 0 -1 1 x
v 1 0 0 y
x 0 0 1
x 0 1 1
x 1 1 0
====
c @@ statement-expr-near @@ R15 near miss: a plain parenthesized expression: judged
int f(int x) {
    int y = (x = g());
    return y;
}
----
s 0 -1 1 0 0
s 1 -1 9 0 0
v 0 -1 1 x
v 1 0 0 y
x 0 0 1
x 0 0 0
x 0 1 1
x 1 1 0
====
cpp @@ statement-expr-lambda @@ R15 near miss: a statement expression inside a lambda is the lambda's own: the outer unit is judged
int f(int v) {
    auto h = [&]() { return ({ v + 1; }); };
    return h();
}
----
s 0 -1 1 0 0
s 1 -1 9 0 0
v 0 -1 3 v
v 1 0 8 h
x 0 1 1
x 1 1 0
"#;

#[test]
fn macros_lower_as_the_table_says() {
    run_table(TABLE);
}
