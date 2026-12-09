//! R14 in C and C++ (the C table serves both): a store before a
//! do-while that the body overwrites is dead; a read in the body before
//! the overwrite, a break before it, or a continue to a test reading the
//! variable keeps it; `while (0)` after a body that never completes is
//! unreachable, after one that may complete runs once.

pub(crate) const C_FAMILY: &str = r#"
c @@ overwritten @@ R14: the body overwrites the store before any read, every round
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
c @@ read-first @@ R14 near miss: the body reads the store before overwriting it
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
c @@ break-first @@ R14 near miss: the body may break before the overwrite; the read after the loop keeps the store
int f(int n) {
    int x = 1;
    do {
        if (n) break;
        x = g(n);
    } while (n > 0);
    return x;
}
----
====
c @@ continue-first @@ R14 near miss: a continue before the overwrite reaches the test, which reads the store
int f(int n) {
    int x = 1;
    do {
        if (n--) continue;
        x = g(n);
    } while (x > 0);
    return 0;
}
----
====
c @@ once-returning @@ R14: the body always returns, so `while (0)` and what follows never run; the constant test is no code (S1), so the finding starts at what follows
int f(void) {
    do {
        return g();
    } while (0);
    h();
}
----
unreachable 5
====
c @@ once @@ R14 near miss: `do { … } while (0)` whose body may complete runs once and leaves
int f(int c) {
    do {
        if (c) return 1;
    } while (0);
    return 2;
}
----
====
c @@ once-double-zero @@ R14: `while (00)` is zero too: after a body that always returns it never runs; the constant test is no code (S1), so the finding starts at what follows
int f(void) {
    do {
        return g();
    } while (00);
    h();
}
----
unreachable 5
====
c @@ hex-not-zero @@ R14 near miss: `while (0xA)` is no zero; the back edge stays, so the store read at the body's start is live
int f(int x) {
    do {
        use(x);
        x = next();
    } while (0xA);
    return 0;
}
----
====
c @@ suffix-general @@ R14 near miss: `while (0u)` takes the general shape: the same findings as `while (c)` (the next block)
int f(int x) {
    do {
        use(x);
        x = next();
    } while (0u);
    return 0;
}
----
====
c @@ variable-general @@ R14: the general shape `while (c)` the block above is read against
int f(int x, int c) {
    do {
        use(x);
        x = next();
    } while (c);
    return 0;
}
----
====
cpp @@ overwritten @@ R14 (C++): the body overwrites the store before any read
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
cpp @@ read-first @@ R14 near miss (C++): the body reads the store before overwriting it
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
cpp @@ break-first @@ R14 near miss (C++): a break before the overwrite keeps the store for the read after
int f(int n) {
    int x = 1;
    do {
        if (n) break;
        x = g(n);
    } while (n > 0);
    return x;
}
----
====
cpp @@ continue-first @@ R14 near miss (C++): a continue reaches the test reading the store
int f(int n) {
    int x = 1;
    do {
        if (n--) continue;
        x = g(n);
    } while (x > 0);
    return 0;
}
----
====
cpp @@ once-returning @@ R14 (C++): `while (false)` after a body that always returns never runs; the constant test is no code (S1), so the finding starts at what follows
int f() {
    do {
        return g();
    } while (false);
    h();
}
----
unreachable 5
====
cpp @@ once @@ R14 near miss (C++): a body that may complete runs once and leaves
int f(int c) {
    do {
        if (c) return 1;
    } while (false);
    return 2;
}
----
"#;
