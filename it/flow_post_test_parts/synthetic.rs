//! Node F2 (BRIEF 14.3): S1, a statement that stands for no source text
//! (a label the lowering makes, a post-test loop's exit or constant
//! test) never starts or ends an unreachable finding, and a run left
//! with nothing real is none; S2, a number literal is true only when
//! its whole text is ASCII digits with one not `0`. Each with the near
//! miss that must still report.

pub(crate) const SYNTHETIC_TRUTH: &str = r#"
c @@ all-break-while-zero @@ S1: every path through the body breaks, so `while (0)` is never tested; a constant test is no code: no finding
int f(int a) {
    int r;
    do {
        if (a) {
            r = 1;
            break;
        }
        r = 2;
        break;
    } while (0);
    return r;
}
----
====
c @@ all-goto-while-zero @@ S1: every path through the body jumps out by goto: no finding
int f(int a) {
    int r = 0;
    do {
        if (a) goto out;
        r = g();
        goto out;
    } while (0);
out:
    return r;
}
----
====
c @@ condition-never-tested @@ S1 near miss: a real condition after a body that always returns is unreachable code, and the store only it reads is dead
int f(void) {
    int lim = 3;
    do {
        return g();
    } while (lim--);
}
----
unreachable 5
dead_store 2 lim
====
c @@ for-update-dead @@ S1 near miss: a for whose body always leaves still reports its update, at the update's own line
int f(int n) {
    int i;
    for (i = 0; i < n; i++) {
        return g();
    }
    return 0;
}
----
unreachable 3
====
c @@ while-one-infinite @@ S1 / S2 near miss: `while (1)` never leaves: the code after the loop is unreachable
int f(void) {
    int r = 0;
    do {
        r += g();
    } while (1);
    return r;
}
----
unreachable 6
====
c @@ one-suffix-general @@ S2: `while (1u)` takes the general shape: the store before it is read after the loop
int f(void) {
    int q = 0;
    while (1u) {
        q = g();
        if (q) break;
    }
    return q;
}
----
====
c @@ zero-exponent-while @@ S2: `0e5` is no true literal: the loop may not run, nothing after it is unreachable
int f(void) {
    int n = 0;
    while (0e5) {
        n = g();
    }
    return n;
}
----
====
c @@ zero-exponent-do @@ S2: `while (0e5)` takes the general shape: only the initial store the body overwrites is dead
int f(void) {
    int x = 1;
    do {
        x = g();
    } while (0e5);
    return x;
}
----
dead_store 2 x
====
c @@ tiny-exponent-do @@ S2: `1e-400` is no true literal either
int f(void) {
    int w = 1;
    do {
        w = g();
    } while (1e-400);
    return w;
}
----
dead_store 2 w
====
lua @@ all-break-until-false @@ S1: every path through the body breaks, so `until false` is never tested: no finding
local function f(g)
  local n
  repeat
    n = g()
    if n then break end
    n = 0
    break
  until false
  return n
end
----
====
py @@ for-else-no-break @@ S1: a loop holding no break always reaches its else; the else-label stands for no code: no finding
def f(it):
    for x in it:
        if x:
            return x
    else:
        return None
----
====
py @@ while-else-no-break @@ S1: the same for while ... else
def f(it):
    while it:
        if it.pop():
            return 1
    else:
        return 0
----
====
py @@ after-loop-else @@ S1 near miss: real code after a loop-else that returns is unreachable, starting at that code's own line
def f(it):
    for x in it:
        if x:
            return x
    else:
        return None
    print(it)
----
unreachable 7
"#;
