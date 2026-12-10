use super::*;
use crate::config::{Config, canonical};
use crate::testutil::scratch;

/// The tier is the class's own: unset reads the core's factory value
/// (`deny`, budget 0 — plan v2.36 step 7), a declared tier reads itself,
/// and a mistyped one is refused by name — never rendered as something
/// that looks armed. The factory value and the silent tier are two
/// constants answering two questions.
#[test]
fn the_tier_is_declared_defaulted_or_refused_by_name() {
    let none = TombstoneCfg::default();
    assert_eq!((none.tier(), none.budget()), ("deny", 0));
    assert_eq!(
        (factory().tier, factory().budget, factory().instructed_cap),
        ("deny", 0, "warn")
    );
    assert_eq!(crate::config::SILENT_TIER, "observe");
    let back = TombstoneCfg {
        tier: Some(crate::config::SILENT_TIER.into()),
        ..TombstoneCfg::default()
    };
    assert_eq!(
        back.tier(),
        crate::config::SILENT_TIER,
        "the one-line way back"
    );
    let warn = TombstoneCfg {
        tier: Some("warn".into()),
        ..TombstoneCfg::default()
    };
    assert_eq!((warn.tier(), warn.fault()), ("warn", None));
    let typo = TombstoneCfg {
        tier: Some("Deny".into()),
        ..TombstoneCfg::default()
    };
    let fault = typo.fault().expect("a typo is refused");
    assert!(fault.contains("[tombstone] tier \"Deny\""), "{fault}");
    assert!(fault.contains("observe | warn | ask | deny"), "{fault}");
}

/// Every key is a canonical-form knob: the factory tier and budget
/// spelled out are silence, each other declaration moves the digest by
/// name, and no two move it the same way.
#[test]
fn the_table_enters_the_knob_fingerprint_like_any_other() {
    let parse = |toml: &str| toml::from_str::<Config>(toml).expect(toml);
    for silent in [
        "[tombstone]\ntier = \"deny\"\n",
        "[tombstone]\nbudget = 0\n",
        "[tombstone]\ninstructions = true\n",
    ] {
        assert_eq!(parse(silent).knobs_digest(), None, "{silent}");
    }
    let moved = [
        "[tombstone]\ntier = \"warn\"\n",
        "[tombstone]\nbudget = 1\n",
        "[tombstone]\ntier = \"observe\"\n",
        "[tombstone]\nledger = [\"docs/plan.md\"]\n",
        "[tombstone]\nterms = [\"pork\"]\n",
        "[tombstone]\ninstructions = false\n",
    ];
    let mut digests: Vec<u64> = moved
        .iter()
        .map(|t| {
            parse(t)
                .knobs_digest()
                .unwrap_or_else(|| panic!("moves: {t}"))
        })
        .collect();
    digests.sort_unstable();
    digests.dedup();
    assert_eq!(
        digests.len(),
        moved.len(),
        "each key moves the digest on its own"
    );
    assert_eq!(
        canonical(&parse(moved[1])),
        serde_json::json!({"tombstone": {"budget": 1}})
    );
}

/// An unknown key is refused like any table's; a ledger glob and the
/// tier are judged at the load throat, and each refusal names its key.
#[test]
fn an_unknown_key_a_bad_glob_or_a_bad_tier_is_refused_at_load() {
    let err = toml::from_str::<Config>("[tombstone]\nexclude = [\"x\"]\n").unwrap_err();
    assert!(err.to_string().contains("exclude"), "{err}");
    let dir = scratch("tombstone-cfg");
    let refused = |table: &str, names: &str| {
        std::fs::write(dir.join("ce.toml"), table).expect("write ce.toml");
        let fault = Config::load(&dir).expect_err(table);
        assert!(fault.contains(names), "{fault}");
    };
    refused("[tombstone]\nledger = [\"!docs/\"]\n", "[tombstone] ledger");
    refused("[tombstone]\ntier = \"Deny\"\n", "[tombstone] tier");
    let _ = std::fs::remove_dir_all(&dir);
}

/// The prompt leg reads by default; `false` parses and turns it off.
#[test]
fn instructions_default_true_and_false_turns_the_leg_off() {
    assert!(TombstoneCfg::default().instructions());
    let off: Config = toml::from_str("[tombstone]\ninstructions = false\n").expect("parses");
    assert!(!off.tombstone.instructions());
}
