use super::*;

fn armed() -> Config {
    toml::from_str("[cancel]\ntier = \"observe\"\n").expect("armed")
}

/// One edited Python pair carrying a dead store a later write overrides.
fn loaded() -> Loaded {
    Loaded {
        pair: (Some("a.py".into()), Some("a.py".into())),
        rel: "a.py".into(),
        before: "def f(a, b):\n    t = a + b\n    return t\n".into(),
        after: "def f(a, b):\n    t = a + b\n    t = 0\n    return t\n".into(),
        lang: crate::scan::lang::Lang::Python,
    }
}

/// Plan v2.36 step 6: the pairs and the after sides the flow leg judged
/// are walked together, so a leg handed after sides with no pair beside
/// them (the unchanged arm reads no pair) or more after sides than
/// pairs reads what lines up and never panics.
#[test]
fn after_sides_with_no_pair_beside_them_read_nothing() {
    let cfg = armed();
    let texts = (vec![loaded()], 0);
    let afters = || -> Afters { vec![Some(Ok(Vec::new())), Some(Ok(Vec::new()))] };
    let off = leg(false, Some(&texts), Some(&cfg), (None, afters())).expect("armed");
    assert_eq!(off.row()[..2], [1, 0]);
    let on = leg(true, Some(&texts), Some(&cfg), (None, afters())).expect("armed");
    // no core link: the one pair that lines up reads its before side's
    // named reason, so ways (u) and (d) count it unread
    assert_eq!(on.feed["flow_unread"], 1, "{}", on.feed);
}
