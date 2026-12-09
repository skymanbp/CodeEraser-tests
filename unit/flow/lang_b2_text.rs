//! The B2 rulings of the flow-macro lane on text the tree does not
//! show as statements, each with its near miss: a lone `;` lowered as
//! nothing (R11); a local a macro of the file names is address-taken
//! (R12); a template argument in a declaration's type is read.

use crate::flow::lower::shape::run_table;

const TABLE: &str = r#"
lua @@ empty-after-goto @@ R11: the `;` after a goto is no statement, so nothing is unreachable
local function f()
  goto l2;
  ::l2::
  return 0
end
----
s 0 -1 13 0 1
s 1 -1 14 0 0
s 2 -1 9 0 0
====
rs @@ empty-after-return @@ R11: Rust's empty statement after a return is no statement
fn f() -> i32 {
    return 1;;
}
----
s 0 -1 9 0 0
====
go @@ empty-after-return @@ R11: Go's empty statement after a return is no statement
func f() int {
	return 1;;
}
----
s 0 -1 9 0 0
====
cpp @@ empty-after-return @@ R11: a lone `;` after a return is no statement; a real one after it still is
int f(int a) {
    return a;
    ;
    a++;
}
----
s 0 -1 9 0 0
s 1 -1 1 0 0
v 0 -1 1 a
x 0 0 0
x 1 0 2
====
c @@ macro-local-read @@ R12: an object-like macro of the file naming a local makes it address-taken
#define LOG printf("%d\n", count)
int f(int n) {
    int count = n * 2;
    LOG;
    return n;
}
----
s 0 -1 1 0 0
s 1 -1 1 0 0
s 2 -1 9 0 0
v 0 -1 1 n
v 1 0 8 count
x 0 0 0
x 0 1 1
x 2 0 0
====
c @@ macro-local-write @@ R12: a function-like macro writing a local makes it address-taken
#define BUMP() (total += 1)
int g(int n) {
    int total = 0;
    BUMP();
    total = n;
    return total;
}
----
s 0 -1 1 0 0
s 1 -1 1 0 0
s 2 -1 1 0 0
s 3 -1 9 0 0
v 0 -1 1 n
v 1 0 8 total
x 0 1 1
x 2 0 0
x 2 1 1
x 3 1 0
====
c @@ macro-param @@ R12 near miss: the macro's own parameter is no local of the unit
#define TWICE(x) ((x) + (x))
int h(int n) {
    int x = 1;
    int r = TWICE(n);
    return r;
}
----
s 0 -1 1 0 0
s 1 -1 1 0 0
s 2 -1 9 0 0
v 0 -1 1 n
v 1 0 0 x
v 2 1 0 r
x 0 1 1
x 1 0 0
x 1 2 1
x 2 2 0
====
c @@ macro-unnamed @@ R12 near miss: a macro the unit never names marks nothing; one named through another macro does
#define NEVER (seen + 1)
#define OUTER LOG2
#define LOG2 printf("%d", hits)
int k(int n) {
    int seen = 1;
    int hits = n;
    OUTER;
    return n;
}
----
s 0 -1 1 0 0
s 1 -1 1 0 0
s 2 -1 1 0 0
s 3 -1 9 0 0
v 0 -1 1 n
v 1 0 0 seen
v 2 1 8 hits
x 0 1 1
x 1 0 0
x 1 2 1
x 3 0 0
====
cpp @@ template-type @@ a name in a template argument of a declaration's type is read (the holder's type of an item with no initializer)
int f() {
    constexpr int n = 3;
    std::array<int, n> a;
    use(a);
    return 0;
}
----
s 0 -1 1 0 0
s 1 -1 1 0 0
s 2 -1 1 0 0
s 3 -1 9 0 0
v 0 0 0 n
v 1 1 8 a
x 0 0 1
x 1 0 0
x 2 1 0
"#;

#[test]
fn b2_text_rules_lower_as_the_table_says() {
    run_table(TABLE);
}
