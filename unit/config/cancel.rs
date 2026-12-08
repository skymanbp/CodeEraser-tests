use super::*;
use crate::config::Config;

/// Undeclared, the class is off; a declared tier reads itself; `ask`
/// and a typo are refused by name.
#[test]
fn the_tier_is_off_declared_or_refused_by_name() {
    assert_eq!(
        (CancelCfg::default().tier(), CancelCfg::default().shown()),
        (None, "off")
    );
    let with = |t: &str| CancelCfg {
        tier: Some(t.into()),
        ..CancelCfg::default()
    };
    for t in CANCEL_TIERS {
        assert_eq!((with(t).tier(), with(t).fault()), (Some(t), None));
    }
    for bad in ["ask", "Deny", "off"] {
        let fault = with(bad).fault().expect("refused");
        assert!(fault.contains("[cancel] tier"), "{fault}");
        assert!(fault.contains("observe | warn | deny"), "{fault}");
    }
}

/// A repository without the table keeps its digest; each declared key
/// moves it, and no two the same way.
#[test]
fn only_a_declared_key_moves_the_knob_fingerprint() {
    let parse = |toml: &str| toml::from_str::<Config>(toml).expect(toml);
    assert_eq!(parse("").knobs_digest(), None);
    assert_eq!(parse("[cancel]\n").knobs_digest(), None);
    let moved = [
        parse("[cancel]\ntier = \"observe\"\n").knobs_digest(),
        parse("[cancel]\ntier = \"deny\"\n").knobs_digest(),
        parse("[cancel]\nbudget = 0\n").knobs_digest(),
    ];
    assert!(moved.iter().all(Option::is_some), "{moved:?}");
    let mut distinct = moved.to_vec();
    distinct.sort_unstable();
    distinct.dedup();
    assert_eq!(distinct.len(), moved.len());
}
