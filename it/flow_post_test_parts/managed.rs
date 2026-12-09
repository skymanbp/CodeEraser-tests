//! R14 in Java, TypeScript, TSX and Lua: the same cases as the C family,
//! Lua's `repeat … until` with its exit on a true condition, a `goto` to a
//! label before `until` for the continue case, and a local declared in
//! the body read by `until`.

pub(crate) const MANAGED: &str = r#"
java @@ overwritten @@ R14: the body overwrites the store before any read
int f(int n) {
    int x = 1;
    do {
        x = g(n);
        n--;
    } while (n > 0);
    return x;
}
----
dead_store 2 x
====
java @@ read-first @@ R14 near miss: the body reads the store before overwriting it
int f(int n) {
    int x = 1;
    do {
        n += x;
        x = g(n);
    } while (n > 0);
    return x;
}
----
====
java @@ break-first @@ R14 near miss: a break before the overwrite keeps the store for the read after
int f(int n) {
    int x = 1;
    do {
        if (n > 0) break;
        x = g(n);
    } while (n > 0);
    return x;
}
----
====
java @@ continue-first @@ R14 near miss: a continue reaches the test reading the store
int f(int n) {
    int x = 1;
    do {
        if (n-- > 0) continue;
        x = g(n);
    } while (x > 0);
    return 0;
}
----
====
java @@ once-returning @@ R14: `while (false)` after a body that always returns never runs; the constant test is no code (S1), so the finding starts at what follows
int f() {
    do {
        return g();
    } while (false);
    h();
}
----
unreachable 5
====
java @@ once @@ R14 near miss: a body that may complete runs once and leaves
int f(boolean c) {
    do {
        if (c) return 1;
    } while (false);
    return 2;
}
----
====
ts @@ overwritten @@ R14: the body overwrites the store before any read
function f(n: number) {
    let x = 1;
    do {
        x = g(n);
        n--;
    } while (n > 0);
    return x;
}
----
dead_store 2 x
====
ts @@ read-first @@ R14 near miss: the body reads the store before overwriting it
function f(n: number) {
    let x = 1;
    do {
        n += x;
        x = g(n);
    } while (n > 0);
    return x;
}
----
====
ts @@ break-first @@ R14 near miss: a break before the overwrite keeps the store for the read after
function f(n: number) {
    let x = 1;
    do {
        if (n) break;
        x = g(n);
    } while (n > 0);
    return x;
}
----
====
ts @@ continue-first @@ R14 near miss: a continue reaches the test reading the store
function f(n: number) {
    let x = 1;
    do {
        if (n--) continue;
        x = g(n);
    } while (x > 0);
    return 0;
}
----
====
ts @@ once-returning @@ R14: `while (false)` after a body that always returns never runs; the constant test is no code (S1), so the finding starts at what follows
function f() {
    do {
        return g();
    } while (false);
    h();
}
----
unreachable 5
====
ts @@ once @@ R14 near miss: a body that may complete runs once and leaves
function f(c: boolean) {
    do {
        if (c) return 1;
    } while (false);
    return 2;
}
----
====
tsx @@ overwritten @@ R14 (TSX): the body overwrites the store before any read
function f(n: number) {
    let x = 1;
    do {
        x = g(n);
        n--;
    } while (n > 0);
    return x;
}
----
dead_store 2 x
====
tsx @@ continue-first @@ R14 near miss (TSX): a continue reaches the test reading the store
function f(n: number) {
    let x = 1;
    do {
        if (n--) continue;
        x = g(n);
    } while (x > 0);
    return 0;
}
----
====
tsx @@ once @@ R14 near miss (TSX): a body that may complete runs once and leaves
function f(c: boolean) {
    do {
        if (c) return 1;
    } while (false);
    return 2;
}
----
====
lua @@ overwritten @@ R14: the body overwrites the store before any read
local function f(n)
  local x = 1
  repeat
    x = g(n)
    n = n - 1
  until n <= 0
  return x
end
----
dead_store 2 x
====
lua @@ read-first @@ R14 near miss: the body reads the store before overwriting it
local function f(n)
  local x = 1
  repeat
    n = n + x
    x = g(n)
  until n <= 0
  return x
end
----
====
lua @@ break-first @@ R14 near miss: a break before the overwrite keeps the store for the read after
local function f(n)
  local x = 1
  repeat
    if n > 0 then break end
    x = g(n)
  until n <= 0
  return x
end
----
====
lua @@ continue-first @@ R14 near miss: a goto to a label before `until` reaches the test reading the store
local function f(n)
  local x = 1
  repeat
    if n > 0 then goto continue end
    x = g(n)
    ::continue::
  until x > 0
  return 0
end
----
====
lua @@ once-returning @@ R14: `until true` after a body that always returns never runs; the constant test is no code (S1), so the finding starts at what follows
local function f()
  repeat
    return g()
  until true
  h()
end
----
unreachable 5
====
lua @@ once @@ R14 near miss: a body that may complete runs once and leaves
local function f(c)
  repeat
    if c then return 1 end
  until true
  return 2
end
----
====
lua @@ until-reads-local @@ R14 near miss: `until` reads the body's local, so its store is used
local function f()
  repeat
    local x = g()
  until x
end
----
"#;
