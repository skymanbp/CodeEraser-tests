use super::*;
use crate::tombstone::{Findings, Kind, Row};
use serde_json::json;

fn row(kind: Kind, marks: usize, names: usize) -> Row {
    Row {
        file: "f.md".into(),
        line: 1,
        kind,
        marks,
        negs: 0,
        source: u8::from(names > 0),
        names,
        name: String::new(),
        excerpt: String::new(),
        ledger: 0,
    }
}

/// Rows go out five wide: the five measured integers in measurement
/// order — the negations and the source as the row carries them.
#[test]
fn rows_are_five_integers_in_measurement_order_and_the_budget_is_knob_zero() {
    let negated = Row {
        negs: 2,
        source: 5,
        ..row(Kind::Prose, 0, 2)
    };
    let f = Findings {
        rows: vec![
            row(Kind::Bracketed, 0, 1),
            row(Kind::Prose, 2, 1),
            row(Kind::Bare, 0, 3),
            row(Kind::Prose, 1, 0),
            negated,
        ],
        ..Default::default()
    };
    let sent = rows(&f);
    let want = [
        [0, 0, 1, 0, 1],
        [2, 2, 1, 0, 1],
        [1, 0, 3, 0, 1],
        [2, 1, 0, 0, 0],
        [2, 0, 2, 2, 5],
    ];
    assert_eq!(sent, want);
    assert_eq!(
        body(&sent, Some(3)),
        json!({"rows": want, "knobs": [[0, 3]]})
    );
    assert_eq!(body::<WireRow>(&[], None), json!({"rows": [], "knobs": []}));
}

/// A whole tombstone/2 reply, the keys of `edit` laid over it.
fn reply(edit: Value) -> Value {
    let mut r = json!({
        "sites": [0, 2, 3],
        "counts": {"label": 1, "prose": 2, "rows": 4, "instructed": 1, "avoidBare": 1},
        "over": true, "instructed": [3], "overInstructed": false
    });
    for (k, v) in edit.as_object().into_iter().flatten() {
        r[k] = v.clone();
    }
    r
}

#[test]
fn consume_relays_the_verdict_and_names_every_non_judgment() {
    assert_eq!(
        consume(&reply(json!({})), 4),
        Ok(Judged {
            sites: vec![0, 2, 3],
            label: 1,
            prose: 2,
            over: true,
            instructed: vec![3],
            over_instructed: false,
            avoid_bare: 1,
        })
    );
    assert_eq!(
        consume(
            &json!({"degraded": true, "reason": "tombstone_too_large"}),
            3
        ),
        Err("tombstone_too_large".to_string())
    );
    let skew = consume(&reply(json!({"sites": [5, 6, 7]})), 3);
    assert!(
        skew.as_ref().is_err_and(|e| e.contains("wire skew")),
        "{skew:?}"
    );
    let short = consume(&json!({"sites": [], "over": false}), 0);
    assert!(
        short.as_ref().is_err_and(|e| e.contains("counts.label")),
        "{short:?}"
    );
    let empty = json!({"sites": [], "counts": {"label": 0, "prose": 0, "rows": 0}, "over": false});
    assert_eq!(consume(&empty, 0), Ok(Judged::default()));
}

/// A malformed reply is never read as a healthy one (codex review
/// 2026-09-04): the site table must ascend, the counts must add up to
/// it, `over` must be a boolean — and, since tombstone/2, the
/// instructed table must ascend within the sites, its count must agree,
/// and `overInstructed` and `avoidBare` must be there.
#[test]
fn consume_refuses_a_reply_that_is_not_this_core_s_shape() {
    let counts =
        |instructed: u64| json!({"label": 1, "prose": 2, "instructed": instructed, "avoidBare": 0});
    let bad = [
        (json!({"sites": [3, 0, 2]}), "ascend"),
        (json!({"sites": [0, 0, 2]}), "ascend"),
        (
            json!({"counts": {"label": 1, "prose": 1, "instructed": 1, "avoidBare": 0}}),
            "counts disagree",
        ),
        (json!({"over": null}), "over"),
        (json!({"over": "yes"}), "over"),
        (json!({"instructed": [1]}), "instructed must ascend"),
        (
            json!({"instructed": [3, 2], "counts": counts(2)}),
            "instructed must ascend",
        ),
        (json!({"instructed": null}), "instructed"),
        (json!({"counts": counts(2)}), "instructed count"),
        (json!({"overInstructed": null}), "overInstructed"),
        (
            json!({"counts": {"label": 1, "prose": 2, "instructed": 1}}),
            "avoidBare",
        ),
    ];
    for (edit, why) in bad {
        let r = reply(edit);
        let got = consume(&r, 4);
        assert!(got.as_ref().is_err_and(|e| e.contains(why)), "{r}: {got:?}");
    }
}

/// The site kinds' names are the package's, by the code the wire sends
/// (`kind as u64`): the three names the Rust match once spelled.
#[test]
fn kind_names_read_the_package_by_wire_code() {
    use crate::tombstone::Kind;
    let names = [Kind::Bracketed, Kind::Bare, Kind::Prose].map(|k| (k as u64, k.name()));
    assert_eq!(names, [(0, "bracketed"), (1, "bare"), (2, "prose")]);
}
