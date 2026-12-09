//! R13 at a loop's slots (BRIEF 12.2; coordinator's F0 check 1): a
//! store that IS a for's condition is tested by the loop, so its value
//! is used and the variable read after it; the same store in the init
//! slot is dropped. In the pinned TypeScript, Java and C grammars the
//! condition is the expression itself, no expression_statement around
//! it (the init may be either), so no row is needed for the condition.

use crate::flow::lower::shape::run_table;

const TABLE: &str = r#"
ts @@ for-condition @@ R13: `el = els[i]` as the for's condition is tested each round, so el is read after the store
function f(els: number[]) {
    for (let i = 0, el; el = els[i]; i++) { use(i); }
}
----
s 0 -1 1 0 0
s 1 -1 3 0 0
s 2 1 0 0 0
s 3 2 1 0 0
s 4 1 14 32 0
s 5 4 1 0 0
v 0 -1 1 els
v 1 0 0 i
v 2 0 0 el
x 0 1 1
x 1 0 0
x 1 1 0
x 1 2 1
x 1 2 0
x 3 1 0
x 5 1 2
====
ts @@ for-init @@ R13 near miss: the same store in the init slot is dropped
function f() {
    let el;
    for (el = first(); ; ) {}
}
----
s 0 -1 1 0 0
s 1 -1 1 0 0
s 2 -1 3 2 0
s 3 2 0 16 0
v 0 0 0 el
x 1 0 1
====
java @@ for-condition @@ R13: a store as the for's condition is read after it
void f() {
    int x;
    for (; (x = g()) != 0; ) {}
}
----
s 0 -1 1 0 0
s 1 -1 3 0 0
s 2 1 0 16 0
v 0 0 0 x
x 1 0 1
x 1 0 0
====
c @@ for-condition @@ R13: a store as the for's condition is read after it
int f(void) {
    int x;
    for (; x = g(); ) {}
    return 0;
}
----
s 0 -1 1 0 0
s 1 -1 3 0 0
s 2 1 0 16 0
s 3 -1 9 0 0
v 0 0 0 x
x 1 0 1
x 1 0 0
"#;

#[test]
fn r13_loop_slots_lower_as_the_table_says() {
    run_table(TABLE);
}
