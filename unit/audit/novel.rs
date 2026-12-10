use super::*;

/// A second reply as the core shapes it.
fn reply(dups: Value, novel: Value, degraded: bool) -> Value {
    json!({"dups": dups, "novel": novel, "fail": true, "degraded": degraded})
}

/// The second reply is read strictly: every row it was sent convicts
/// (each did a moment ago), `novel` ascends within them, and a degraded
/// reply is a named non-count — never a silent zero.
#[test]
fn the_novel_reply_is_read_strictly() {
    let ok = novel(&reply(json!([0, 1, 2]), json!([0, 2]), false), 3);
    assert_eq!(ok, Ok(2));
    let cases = [
        ("degraded", 3, reply(json!([]), json!([]), true)),
        (
            "a row stopped convicting",
            3,
            reply(json!([0, 2]), json!([]), false),
        ),
        (
            "novel out of order",
            2,
            reply(json!([0, 1]), json!([1, 0]), false),
        ),
        (
            "novel past the rows",
            2,
            reply(json!([0, 1]), json!([2]), false),
        ),
        (
            "no novel table",
            1,
            json!({"dups": [0], "fail": true, "degraded": false}),
        ),
    ];
    for (why, sent, r) in cases {
        let got = novel(&r, sent);
        assert!(
            got.as_ref().is_err_and(|e| e.starts_with("core: ")),
            "{why}: {got:?}"
        );
    }
}

fn tok(start_line: usize, end_line: usize, hash: u64) -> Token {
    Token {
        hash,
        start_line,
        end_line,
    }
}

/// A run is read back off its offsets only when the window's first
/// token starts on the block's first line and its last ends on the
/// block's last: anything else is a tree that moved under the audit.
#[test]
fn a_window_counts_only_when_its_lines_are_the_blocks_own() {
    let w = [tok(3, 3, 7), tok(3, 4, 8), tok(5, 5, 9)];
    assert_eq!(checked(Some(&w), 3, 5), Some(vec![7, 8, 9]));
    let moved = [checked(Some(&w), 4, 5), checked(Some(&w), 3, 4)];
    assert_eq!(moved, [None, None]);
    assert_eq!(checked(Some(&[]), 1, 1), None);
    assert_eq!(checked(None, 1, 1), None);
}

/// The work bound: exactly NOVEL_WORK is scanned, one more is not, and
/// the refusal names the work it would have cost.
#[test]
fn the_work_bound_passes_its_value_and_refuses_one_more() {
    assert_eq!(over_work(NOVEL_WORK), None);
    let over = NOVEL_WORK + 1;
    assert_eq!(over_work(over), Some(Unmeasured::Work(over)));
}
