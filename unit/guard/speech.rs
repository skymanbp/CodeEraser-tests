use super::*;
use crate::guard::zone::Budget;
use crate::tombstone::{Kind, Row};

fn site(file: &str, line: usize, kind: Kind) -> Row {
    Row {
        file: file.into(),
        line,
        kind,
        marks: 0,
        negs: 0,
        source: 1,
        names: 1,
        name: String::new(),
        excerpt: String::new(),
        ledger: 0,
    }
}

/// One rule of each kind, in the order the hook gathers them.
fn every_rule() -> Vec<Said> {
    let m = |file: &str, start| Match {
        file: file.into(),
        start,
        end: start + 8,
        tokens: 60,
    };
    vec![
        Said::Duplicate {
            file: "b.rs".into(),
            regions: 4,
            top: vec![m("a.rs", 1), m("c.rs", 20)],
        },
        Said::OverBudget {
            file: "b.rs".into(),
            lines: 760,
            cap: 750,
            fence: Fence::Drifted,
            before: Some(740),
            kind: Budget::Crossing,
        },
        Said::Zone {
            file: "z.rs".into(),
            lines: 600,
            permille: 666,
            soft: 300,
            cap: 750,
        },
        Said::Tombstone {
            sites: 3,
            budget: 0,
            fence: Fence::Unreadable,
            shown: vec![
                site("r.md", 1, Kind::Bracketed),
                site("s.md", 4, Kind::Prose),
            ],
        },
        Said::FlowNovel {
            file: "b.py".into(),
            novel: 2,
            unit: "gone".into(),
            kind: 1,
            line: 3,
        },
        Said::ConfigUnreadable("TOML parse error".into()),
    ]
}

#[test]
fn every_rule_is_one_say_row_and_every_string_a_reference() {
    let body = Strings::of(&every_rule()).body();
    let rows = serde_json::json!({
        "say": [
            [0, 0, 4, 0, 2, 0, 0],
            [1, 1, 760, 750, 1, 740, 0],
            [2, 2, 600, 666, 300, 750, 0],
            [3, 3, 0, 2, 0, 2, 0],
            [4, 3, 2, 0, 1, 3, 0],
            [5, 0, 0, 0, 0, 0, 0],
        ],
        "matches": [[0, 1, 9, 60], [1, 20, 28, 60]],
        "places": [[0, 1, 0], [1, 4, 2]],
    });
    assert_eq!(body["rows"], rows);
    let ranges =
        serde_json::json!({"files": 4, "matches": 2, "places": 2, "units": 1, "errors": 1});
    assert_eq!(body["ranges"], ranges);
    assert_eq!(
        (body["family"].as_str(), &body["facts"]),
        (Some("guard"), &serde_json::json!({}))
    );
    assert_eq!(body["lang"], lines::lang());
    let strings = serde_json::json!({
        "file": ["b.rs", "b.rs", "z.rs", "b.py"],
        "match_file": ["a.rs", "c.rs"],
        "place_file": ["r.md", "s.md"],
        "unit": ["gone"],
        "error": ["TOML parse error"],
    });
    assert_eq!(
        body["strings"], strings,
        "every string by its reference class"
    );
}

#[test]
fn the_fallback_names_every_rule_and_why() {
    assert_eq!(
        fallback(&every_rule(), "core_unavailable"),
        "ce: rule duplicate, over_budget, graded_zone, tombstone_over, flow_novel, \
         config_unreadable fired; the core could not phrase the reason: core_unavailable"
    );
}

/// The budget row's kind column (CE.Guard.Document): which sentence the
/// core picks — a crossing of an existing file, a growth, an unread
/// size before (the one-number sentence), a crossing by a new file.
#[test]
fn the_budget_kind_column_names_the_sentence() {
    let codes: Vec<i64> = [
        (Budget::Crossing, true),
        (Budget::Growth, true),
        (Budget::Unread, true),
        (Budget::Crossing, false),
    ]
    .map(|(k, existed)| budget_code(k, existed))
    .to_vec();
    assert_eq!(codes, [0, 1, 2, 3]);
}

/// The instructed rule (plan v2.36 step 3) is rule 6 with its sites,
/// what was asked and its places, the places' strings references.
#[test]
fn the_instructed_rule_is_say_row_six_with_its_places() {
    let said = [Said::TombstoneInstructed {
        sites: 2,
        kinds: 3,
        shown: vec![site("n.md", 3, Kind::Prose)],
    }];
    let body = Strings::of(&said).body();
    assert_eq!(
        body["rows"]["say"],
        serde_json::json!([[6, 2, 3, 0, 1, 0, 0]])
    );
    assert_eq!(body["rows"]["places"], serde_json::json!([[0, 3, 2]]));
    assert_eq!(body["strings"]["place_file"], serde_json::json!(["n.md"]));
    assert_eq!(said[0].code(), "tombstone_instructed");
}
