//! Reads and variables a grammar hides the calls of, lowered as the table
//! says (the flow-macro lane, R2, R5, R6 and R8): a C++ name in a template
//! argument list is read; only a C++ declaration that shows a scalar type
//! is judged (variable flag 8 otherwise); a pack expansion re-reads like
//! an expression loop; a Lua `<close>` local is address-taken. Each rule
//! with its near miss.

use crate::flow::lower::shape::run_table;

const TABLE: &str = r#"
cpp @@ template-read @@ R2: a local read only as a template argument is read; a local never named stays unread
int f(int id) {
    constexpr int n = 3;
    int m = 4;
    return tail<n>(id);
}
----
s 0 -1 1 0 0
s 1 -1 1 0 0
s 2 -1 9 0 0
v 0 -1 1 id
v 1 0 0 n
v 2 1 0 m
x 0 1 1
x 1 2 1
x 2 1 0
x 2 0 0
====
cpp @@ template-read-qualified @@ R2: inside a qualified callee too
int f(int id) {
    int k = 1;
    return ns::get<k>(id);
}
----
s 0 -1 1 0 0
s 1 -1 9 0 0
v 0 -1 1 id
v 1 0 0 k
x 0 1 1
x 1 1 0
x 1 0 0
====
cpp @@ scalar @@ R5: a class type, `auto` from a call and a range-for target are address-taken
int f(int n) {
    std::string s = "a";
    auto r = g(n);
    for (int e : v) {
        n += e;
    }
    s = "b";
    return n;
}
----
s 0 -1 1 0 0
s 1 -1 1 0 0
s 2 -1 3 0 0
s 3 2 1 0 0
s 4 2 0 0 0
s 5 4 1 0 0
s 6 -1 1 0 0
s 7 -1 9 0 0
v 0 -1 1 n
v 1 0 8 s
v 2 1 8 r
v 3 3 8 e
x 0 1 1
x 1 0 0
x 1 2 1
x 3 3 1
x 5 3 0
x 5 0 2
x 6 1 1
x 7 0 0
====
cpp @@ scalar-near @@ R5 near miss: a primitive, a sized type, `std::size_t`, `auto` from a literal and a pointer to a class are judged
int f(int n) {
    unsigned long a = 1;
    std::size_t b = 2;
    auto c = 3;
    std::string *p = nullptr;
    a = n;
    return a + b + c + (p != nullptr);
}
----
s 0 -1 1 0 0
s 1 -1 1 0 0
s 2 -1 1 0 0
s 3 -1 1 0 0
s 4 -1 1 0 0
s 5 -1 9 0 0
v 0 -1 1 n
v 1 0 0 a
v 2 1 0 b
v 3 2 0 c
v 4 3 0 p
x 0 1 1
x 1 2 1
x 2 3 1
x 3 4 1
x 4 0 0
x 4 1 1
x 5 1 0
x 5 2 0
x 5 3 0
x 5 4 0
====
c @@ scalar-c @@ R5 is C++ only: a C struct local is judged
int f(int n) {
    struct pt q;
    q.x = n;
    return n;
}
----
s 0 -1 1 0 0
s 1 -1 1 0 0
s 2 -1 9 0 0
v 0 -1 1 n
v 1 0 0 q
x 1 0 0
x 1 1 0
x 2 0 0
====
cpp @@ pack @@ R6: a pack expansion reads its pattern's names again after it
template <typename... T> void f(T... xs) {
    int k = 0;
    int a[] = {(k = k + xs)...};
}
----
s 0 -1 1 0 0
s 1 -1 1 0 0
v 0 0 0 k
v 1 1 0 a
x 0 0 1
x 1 0 0
x 1 0 1
x 1 0 0
x 1 0 0
x 1 1 1
====
cpp @@ pack-near @@ R6 near miss: the same braced list without the expansion reads once
void f(int x) {
    int k = 0;
    int a[] = {(k = k + x)};
}
----
s 0 -1 1 0 0
s 1 -1 1 0 0
v 0 -1 1 x
v 1 0 0 k
v 2 1 0 a
x 0 1 1
x 1 1 0
x 1 0 0
x 1 1 1
x 1 1 0
x 1 2 1
====
lua @@ close-local @@ R8: a `<close>` local is address-taken; a `<const>` one is judged
local function f(g)
    local x <close> = g()
    local y <const> = 1
    return y
end
----
s 0 -1 1 0 0
s 1 -1 1 0 0
s 2 -1 9 0 0
v 0 -1 1 g
v 1 0 8 x
v 2 1 0 y
x 0 0 0
x 0 1 1
x 1 2 1
x 2 2 0
====
lua @@ close-prefix @@ R8: a leading `<close>` holds for the name after it; a later name of a list closed after its first is judged
local function f(g)
    local <close>x = g()
    local a <close>, b = g(), 1
    return b
end
----
s 0 -1 1 0 0
s 1 -1 1 0 0
s 2 -1 9 0 0
v 0 -1 1 g
v 1 0 8 x
v 2 1 8 a
v 3 1 0 b
x 0 0 0
x 0 1 1
x 1 0 0
x 1 2 1
x 1 3 1
x 2 3 0
"#;

#[test]
fn typed_reads_lower_as_the_table_says() {
    run_table(TABLE);
}
