use super::*;
use crate::config::Config;

/// Undeclared, every kind at the core's factory tier (plan v2.36 step
/// 7); a declared tier runs every kind at it (`off` = none measured);
/// `ask` and a typo are refused by name.
#[test]
fn the_tiers_are_the_factory_declared_or_refused_by_name() {
    let none = CancelCfg::default();
    let shipped: Vec<KindTier> = factory()
        .kinds
        .iter()
        .map(|(_, t)| (*t != "off").then_some(*t))
        .collect();
    assert_eq!((none.tiers(), none.budget()), (shipped, 0));
    assert_eq!(none.shown(), "commented deny, overridden deny");
    let with = |t: &str| CancelCfg {
        tier: Some(t.into()),
        ..CancelCfg::default()
    };
    for t in CANCEL_TIERS {
        let want = (t != "off").then_some(t);
        assert_eq!((with(t).tiers(), with(t).fault()), (vec![want; 5], None));
    }
    assert_eq!(with("off").shown(), "off");
    for bad in ["ask", "Deny", "of"] {
        let fault = with(bad).fault().expect("refused");
        assert!(fault.contains("[cancel] tier"), "{fault}");
        assert!(fault.contains("off | observe | warn | deny"), "{fault}");
    }
}

/// `[cancel.kinds]` turns one kind up or down over `tier`; a name that
/// is no kind, or a tier outside the four, is refused by name.
#[test]
fn a_declared_kind_overrides_the_class_tier() {
    let parse = |toml: &str| toml::from_str::<Config>(toml).expect(toml).cancel;
    let c =
        parse("[cancel]\ntier = \"warn\"\n[cancel.kinds]\ncommented = \"off\"\nshell = \"deny\"\n");
    assert_eq!(c.fault(), None);
    let t = c.tiers();
    assert_eq!(
        t,
        [None, Some("warn"), Some("warn"), Some("warn"), Some("deny")]
    );
    let c = parse("[cancel.kinds]\nswitched = \"warn\"\n");
    assert_eq!(
        c.tiers(),
        [Some("deny"), Some("warn"), Some("deny"), None, None]
    );
    let typo = parse("[cancel.kinds]\ncomented = \"deny\"\n")
        .fault()
        .expect("refused");
    assert!(
        typo.contains("[cancel.kinds] \"comented\": no such kind"),
        "{typo}"
    );
    let tier = parse("[cancel.kinds]\nshell = \"ask\"\n")
        .fault()
        .expect("refused");
    assert!(tier.contains("[cancel.kinds] shell = \"ask\""), "{tier}");
}

/// One table's knob fingerprint.
fn digest(toml: &str) -> Option<u64> {
    toml::from_str::<Config>(toml).expect(toml).knobs_digest()
}

/// A repository without the table keeps its digest, and so does one
/// that spells out the factory values (budget 0, a kind at its own
/// factory tier); every other declared key moves it, no two the same way.
#[test]
fn only_a_declared_key_moves_the_knob_fingerprint() {
    let silent = [
        "",
        "[cancel]\n",
        "[cancel]\nbudget = 0\n",
        "[cancel.kinds]\ncommented = \"deny\"\n",
    ]
    .map(digest);
    assert_eq!(silent, [None; 4]);
    let moved = [
        digest("[cancel]\ntier = \"observe\"\n"),
        digest("[cancel]\ntier = \"deny\"\n"),
        digest("[cancel]\nbudget = 1\n"),
        digest("[cancel]\ntier = \"off\"\n"),
        digest("[cancel.kinds]\nshell = \"warn\"\n"),
    ];
    assert!(moved.iter().all(Option::is_some), "{moved:?}");
    let mut distinct = moved.to_vec();
    distinct.sort_unstable();
    distinct.dedup();
    assert_eq!(distinct.len(), moved.len());
}
