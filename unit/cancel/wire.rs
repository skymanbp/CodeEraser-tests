use super::*;
use crate::cancel::{Measured, Row};
use serde_json::json;

fn measured() -> Measured {
    let row = |kind, tokens, old, new, extra| Row {
        kind,
        tokens,
        old,
        new,
        extra,
        line: 1,
        ..Row::default()
    };
    Measured {
        rows: vec![row(0, 9, 2, 1, 4), row(4, 12, 3, 1, 4), row(4, 2, 1, 1, 2)],
        ..Default::default()
    }
}

/// Rows go out five wide in measurement order; the budget is knob 0.
#[test]
fn rows_are_five_integers_and_the_budget_is_knob_zero() {
    let sent = rows(&measured());
    let want = [[0, 9, 2, 1, 4], [4, 12, 3, 1, 4], [4, 2, 1, 1, 2]];
    assert_eq!(sent, want);
    let body = judged::budget_body(&sent, Some(0));
    assert_eq!(body, json!({"rows": want, "knobs": [[0, 0]]}));
    // plan v2.36 step 7: each kind that is on rides knob kind + 1
    let body = judged::tiered_body(&sent, Some(0), &[[1, 3], [5, 1]]);
    assert_eq!(
        body,
        json!({"rows": want, "knobs": [[0, 0], [1, 3], [5, 1]]})
    );
}

/// A whole reply, the keys of `edit` laid over it.
fn reply(edit: Value) -> Value {
    let mut r = json!({
        "sites": [0, 2],
        "counts": {"rows": 3, "commented": 1, "switched": 0, "overridden": 0, "inverse": 0, "shell": 1},
        "over": true, "overWarn": true, "overDeny": false, "knobs": [[0, 0]], "degraded": false
    });
    for (k, v) in edit.as_object().expect("an object") {
        r[k] = v.clone();
    }
    r
}

/// A healthy reply is relayed; skew and degradation are named.
#[test]
fn replies_are_read_or_refused_by_name() {
    let sent = rows(&measured());
    let ok = consume(&reply(json!({})), &sent).expect("a judgment");
    assert_eq!(
        (
            ok.sites,
            ok.commented,
            ok.shell,
            ok.over,
            ok.over_warn,
            ok.over_deny
        ),
        (vec![0, 2], 1, 1, true, true, false)
    );
    let refused = [
        json!({"sites": [2, 0]}),
        json!({"sites": [3]}),
        json!({"counts": {"rows": 3, "commented": 2, "switched": 0, "overridden": 0, "inverse": 0, "shell": 0}}),
        json!({"counts": {"rows": 3, "shell": 1}}),
        json!({"over": "yes"}),
        json!({"degraded": true, "reason": "cancel_too_large"}),
        json!({"overDeny": null}),
    ];
    let why: Vec<String> = refused
        .iter()
        .map(|e| consume(&reply(e.clone()), &sent).expect_err("refused"))
        .collect();
    assert!(
        why[0].contains("ascend") && why[1].contains("ascend"),
        "{why:?}"
    );
    assert!(
        why[2].contains("per-kind") && why[3].contains("counts.commented"),
        "{why:?}"
    );
    assert!(
        why[4].contains("over") && why[5] == "cancel_too_large" && why[6].contains("overDeny"),
        "{why:?}"
    );
}
