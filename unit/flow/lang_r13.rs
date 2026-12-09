//! R13 of the flow-macro lane (BRIEF 12.2), each case with its near
//! miss: an assignment, a compound assignment, a prefix update or a
//! named expression whose stored value is used reads the variable right
//! after the write (one more `x seq v 0` row); a discarding position
//! (an expression statement, a comma's left operand, a for's update
//! slot) and a postfix update read nothing more.

use crate::flow::lower::shape::run_table;

const TABLE: &str = r#"
c @@ prefix-returned @@ R13: `return ++p;` reads p after the store, so no dead store
int f(int p) {
    return ++p;
}
----
s 0 -1 9 0 0
v 0 -1 1 p
x 0 0 2
x 0 0 0
====
c @@ postfix-returned @@ R13 near miss: `return p++;` yields the old value; the store stays unread
int f(int p) {
    return p++;
}
----
s 0 -1 9 0 0
v 0 -1 1 p
x 0 0 2
====
c @@ prefix-statement @@ R13 near miss: `++p;` as a statement drops the value; the store stays unread
int f(int p) {
    ++p;
    return 0;
}
----
s 0 -1 1 0 0
s 1 -1 9 0 0
v 0 -1 1 p
x 0 0 2
====
c @@ comma-left @@ R13 near miss: a comma's left operand drops its value; the last operand's is used
int f(int p, int q) {
    return (p = 1, q = 2);
}
----
s 0 -1 9 0 0
v 0 -1 1 p
v 1 -1 1 q
x 0 0 1
x 0 1 1
x 0 1 0
====
c @@ for-update @@ R13 near miss: a for's update slot drops the value of `++i`
int f(void) {
    int i;
    for (i = 0; g(); ++i) {}
    return 0;
}
----
s 0 -1 1 0 0
s 1 -1 1 0 0
s 2 -1 3 0 0
s 3 2 0 16 0
s 4 2 14 32 0
s 5 4 1 0 0
s 6 -1 9 0 0
v 0 0 0 i
x 1 0 1
x 5 0 2
====
c @@ while-condition @@ R13: `(c = next()) != 0` reads c after the store; nothing else reads it
int f(void) {
    int c;
    while ((c = next()) != 0) {}
    return 0;
}
----
s 0 -1 1 0 0
s 1 -1 3 0 0
s 2 1 0 16 0
s 3 -1 9 0 0
v 0 0 0 c
x 1 0 1
x 1 0 0
====
c @@ chain @@ R13: `p = q = 0` reads q after writing it
int f(void) {
    int p, q;
    p = q = 0;
    return p;
}
----
s 0 -1 1 0 0
s 1 -1 1 0 0
s 2 -1 9 0 0
v 0 0 0 p
v 1 0 0 q
x 1 1 1
x 1 1 0
x 1 0 1
x 2 0 0
====
c @@ index-postfix @@ R13 near miss: `a[i++] = v` stores into a[...], no variable; the postfix `i++` nested in the index keeps its dead store
int f(int *a, int i, int v) {
    return a[i++] = v;
}
----
s 0 -1 9 0 0
v 0 -1 1 a
v 1 -1 1 i
v 2 -1 1 v
x 0 2 0
x 0 0 0
x 0 1 2
====
c @@ index-prefix @@ R13: `++i` in an index is in value position and reads i after its own store
int f(int *a, int i, int v) {
    return a[++i] = v;
}
----
s 0 -1 9 0 0
v 0 -1 1 a
v 1 -1 1 i
v 2 -1 1 v
x 0 2 0
x 0 0 0
x 0 1 2
x 0 1 0
====
cpp @@ braced-return @@ R13: `return {++begin, kind};` reads begin after the store (fmt core.h:1421)
S f(const char* begin, int kind) {
    return {++begin, kind};
}
----
s 0 -1 9 0 0
v 0 -1 1 begin
v 1 -1 1 kind
x 0 0 2
x 0 0 0
x 0 1 0
====
cpp @@ braced-return-postfix @@ R13 near miss: `return {begin++, kind};` yields the old value
S f(const char* begin, int kind) {
    return {begin++, kind};
}
----
s 0 -1 9 0 0
v 0 -1 1 begin
v 1 -1 1 kind
x 0 0 2
x 0 1 0
====
java @@ prefix-returned @@ R13: `return ++p;` reads p after the store
int f(int p) {
    return ++p;
}
----
s 0 -1 9 0 0
v 0 -1 1 p
x 0 0 2
x 0 0 0
====
java @@ postfix-returned @@ R13 near miss: `return p++;` keeps its dead store
int f(int p) {
    return p++;
}
----
s 0 -1 9 0 0
v 0 -1 1 p
x 0 0 2
====
java @@ while-condition @@ R13: `(c = next()) != 0` reads c after the store
void f() {
    int c;
    while ((c = next()) != 0) {}
}
----
s 0 -1 1 0 0
s 1 -1 3 0 0
s 2 1 0 16 0
v 0 0 0 c
x 1 0 1
x 1 0 0
====
java @@ for-update @@ R13 near miss: a for's update slot drops the value of `++i`
void f() {
    int i;
    for (i = 0; g(); ++i) {}
}
----
s 0 -1 1 0 0
s 1 -1 1 0 0
s 2 -1 3 0 0
s 3 2 0 16 0
s 4 2 14 32 0
s 5 4 1 0 0
v 0 0 0 i
x 1 0 1
x 5 0 2
====
ts @@ compound-returned @@ R13: `return p += 1;` reads p after the store
function f(p: number) {
    return p += 1;
}
----
s 0 -1 9 0 0
v 0 -1 1 p
x 0 0 2
x 0 0 0
====
ts @@ sequence-left @@ R13 near miss: a sequence drops every operand but the last
function f(p: number, q: number) {
    return (p = 1, q = 2);
}
----
s 0 -1 9 0 0
v 0 -1 1 p
v 1 -1 1 q
x 0 0 1
x 0 1 1
x 0 1 0
====
ts @@ statement @@ R13 near miss: an assignment statement drops its value
function f(p: number) {
    p = 1;
    return 0;
}
----
s 0 -1 1 0 0
s 1 -1 9 0 0
v 0 -1 1 p
x 0 0 1
====
tsx @@ prefix-returned @@ R13: TSX reads the same table: `return ++p;` reads p
function f(p: number) {
    return ++p;
}
----
s 0 -1 9 0 0
v 0 -1 1 p
x 0 0 2
x 0 0 0
====
py @@ named-condition @@ R13: `(n := f()) > 1` reads n after the store; nothing else reads it
def g():
    if (n := f()) > 1:
        pass
----
s 0 -1 2 0 0
s 1 0 0 0 0
s 2 1 1 0 0
v 0 0 0 n
x 0 0 1
x 0 0 0
====
py @@ plain-unread @@ R13 near miss: a plain assignment is a statement; its store stays unread
def g():
    n = f()
----
s 0 -1 1 0 0
v 0 0 0 n
x 0 0 1
====
R @@ nested @@ R13: an assignment inside a condition reads its target after the store
f <- function() {
  if ((y <- g()) > 1) h()
}
----
s 0 -1 2 0 0
s 1 0 1 0 0
v 0 0 0 y
x 0 0 1
x 0 0 0
====
R @@ statement @@ R13 near miss: an assignment in statement position, the body's last expression included, drops its value
f <- function() {
  y <- g()
}
----
s 0 -1 1 0 0
v 0 0 0 y
x 0 0 1
"#;

#[test]
fn r13_stored_values_lower_as_the_table_says() {
    run_table(TABLE);
}
