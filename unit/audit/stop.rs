//! The Stop's one output object (plan v2.36 step 7): silent when no
//! project says anything, `systemMessage` for a voice that does not
//! block, `decision: block` whose reason carries every project's lines
//! (the summary among them) when one blocks — never two objects; and
//! the summary's feed counts since the session's previous Stop.

use super::{Spoken, counts, payload};
use crate::hookio::observe_append;
use serde_json::json;

fn said(text: &str, block: bool) -> Spoken {
    Spoken {
        text: text.to_owned(),
        block,
    }
}

#[test]
fn the_stop_prints_one_object_of_the_right_shape() {
    assert_eq!(payload(&[]), None, "no project: silent");
    assert_eq!(payload(&[said("", false)]), None, "nothing said: silent");
    assert_eq!(
        payload(&[said("summary", false)]),
        Some(json!({"systemMessage": "summary"})),
        "a voice that does not block"
    );
    let blocked = payload(&[said("reason summary", true), said("mount voice", false)]);
    assert_eq!(
        blocked,
        Some(json!({"decision": "block", "reason": "reason summary mount voice"})),
        "the block carries every line; one object, no systemMessage beside it"
    );
}

#[test]
fn a_long_voice_is_clipped_like_the_block_reason() {
    let long = "x".repeat(4 * crate::hookio::STOP_BUDGET_TOKENS + 50);
    let out = payload(&[said(&long, false)]).expect("spoken");
    let text = out["systemMessage"].as_str().expect("a string");
    assert!(text.ends_with(crate::hookio::clip_mark()), "{text}");
    assert!(text.len() <= 4 * crate::hookio::STOP_BUDGET_TOKENS);
}

#[test]
fn the_counts_start_after_the_previous_stop() {
    let dir = crate::testutil::scratch("stop-counts");
    let probe = |d: &str| json!({"event": "probe", "file": "a.rs", "decision": d});
    assert_eq!(counts(&dir, "s1"), [0, 0], "no feed");
    observe_append(&dir, Some("s1"), probe("deny"));
    observe_append(&dir, Some("s1"), probe("observe"));
    observe_append(&dir, Some("s2"), probe("deny"));
    assert_eq!(
        counts(&dir, "s1"),
        [2, 1],
        "first Stop: since the session's start"
    );
    observe_append(&dir, Some("s1"), json!({"event": "stop_audit"}));
    assert_eq!(
        counts(&dir, "s1"),
        [0, 0],
        "nothing since the previous Stop"
    );
    observe_append(&dir, Some("s1"), probe("warn"));
    observe_append(&dir, Some("s1"), json!({"event": "tombstone"}));
    assert_eq!(counts(&dir, "s1"), [1, 0], "only probe lines count");
    assert_eq!(counts(&dir, ""), [0, 0], "no session");
    std::fs::remove_dir_all(&dir).ok();
}

/// One refused write per class, as the feed golden shapes it
/// (contracts/fixtures/observe-feed): the probe line carries the hook's
/// decision, the refusing class's own line rides beside it and is never
/// counted — each write is one probed and one refused.
#[test]
fn a_refusal_by_any_class_counts_once() {
    let probe = json!({"event": "probe", "file": "a.rs", "mode": "observe", "matches": 0, "degraded": false, "decision": "deny"});
    let beside = [
        json!({"event": "probe", "matches": 2, "decision": "deny"}),
        json!({"event": "budget", "kind": "growth", "mode": "deny"}),
        json!({"event": "zone", "zone_permille": 900, "mode": "observe"}),
        json!({"event": "tombstone", "mode": "deny", "applied": false}),
        json!({"event": "cancel", "mode": "deny", "applied": false}),
    ];
    for (n, side) in beside.into_iter().enumerate() {
        let dir = crate::testutil::scratch(&format!("stop-refused-{n}"));
        observe_append(&dir, Some("s"), probe.clone());
        if side["event"] != "probe" {
            observe_append(&dir, Some("s"), side.clone());
        }
        assert_eq!(counts(&dir, "s"), [1, 1], "{side}");
        std::fs::remove_dir_all(&dir).ok();
    }
}
