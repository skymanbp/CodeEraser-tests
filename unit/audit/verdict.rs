use super::*;

/// The verdict half of `super::consume` (its indices feed the novelty
/// count, not these legs).
fn consume(reply: &Value, blocks: &[crate::dedup::pairs::Block]) -> Option<Verdict> {
    super::consume(reply, blocks).map(|(v, _)| v)
}

/// A convicted block as the cached result stores it.
fn block(a: &str, b: &str) -> crate::dedup::pairs::Block {
    serde_json::from_value(json!({
        "a_file": a, "a_start": 1, "a_end": 5,
        "b_file": b, "b_start": 9, "b_end": 13,
        "tokens": 50, "distinct": 20, "a_tok": 0, "b_tok": 0,
    }))
    .expect("a block")
}

#[test]
fn convictions_relabel_and_the_fail_bit_relays() {
    let blocks = vec![block("x.rs", "y.rs"), block("y.rs", "z.rs")];
    let reply = json!({"dups": [1], "fail": true, "degraded": false});
    let v = consume(&reply, &blocks).expect("judged");
    assert!(v.fail);
    assert_eq!(v.dups, 1);
    // the convicted row relabels into its own block, not a rendering
    let [b] = v.shown.as_slice() else {
        panic!("one block shown")
    };
    assert_eq!([&b.a_file, &b.b_file], ["y.rs", "z.rs"]);
}

#[test]
fn a_degraded_reply_and_a_skewed_index_both_answer_none() {
    let blocks = vec![block("x.rs", "y.rs")];
    let degraded = json!({"dups": [], "fail": true, "degraded": true});
    assert!(consume(&degraded, &blocks).is_none());
    // index 7 names no block: wire skew, not a rendering guess
    let skewed = json!({"dups": [7], "fail": true, "degraded": false});
    assert!(consume(&skewed, &blocks).is_none());
}

#[test]
fn display_caps_at_ten_but_the_count_stays_true() {
    let blocks: Vec<_> = (0..12)
        .map(|i| block(&format!("a{i}.rs"), "b.rs"))
        .collect();
    let reply = json!({"dups": (0..12).collect::<Vec<usize>>(), "fail": true, "degraded": false});
    let v = consume(&reply, &blocks).expect("judged");
    assert_eq!(v.dups, 12);
    assert_eq!(v.shown.len(), 10);
}

/// v2.35 G5 (R3-8): the module promises the verdict "can never
/// silently pass", so an absent or garbled `fail` is no verdict, and
/// every convicted index is checked — not only the ten shown.
#[test]
fn an_unreadable_fail_bit_and_a_late_skewed_index_answer_none() {
    let blocks = vec![block("a.rs", "b.rs"); 12];
    let late: Vec<usize> = (0..11).chain([99]).collect();
    for (why, reply) in [
        ("no fail bit", json!({"dups": [0], "degraded": false})),
        (
            "a string is no bit",
            json!({"dups": [0], "fail": "true", "degraded": false}),
        ),
        (
            "the twelfth index names no block",
            json!({"dups": late, "fail": true, "degraded": false}),
        ),
    ] {
        assert!(consume(&reply, &blocks).is_none(), "{why}");
    }
}

/// What `consume` alone knows of the novel count (plan v2.36 step 7):
/// nothing convicted is a measured zero; a conviction is unmeasured
/// until the second request counts it — never a silent zero.
#[test]
fn consume_leaves_the_novel_count_unmeasured_only_when_something_convicted() {
    let blocks = vec![block("x.rs", "y.rs")];
    let read = |dups: Vec<usize>| {
        let reply = json!({"dups": dups, "fail": false, "degraded": false});
        consume(&reply, &blocks).expect("judged").novel
    };
    assert_eq!(
        (read(vec![]), read(vec![0])),
        (Ok(0), Err(Unmeasured::Unread("unmeasured".into())))
    );
}

/// The one count a summary line says and what it is (the core's
/// `dupState`): the novel blocks when measured (0), else every convicted
/// block — past the work bound (1) or unread (2); the feed's words stay
/// the reason's own.
#[test]
fn to_report_says_the_count_and_what_it_is() {
    let at = |novel: Result<usize, Unmeasured>| Verdict {
        fail: true,
        dups: 4,
        shown: Vec::new(),
        novel,
        work: 0,
    };
    let why = "cap_files: 9000 files differ from HEAD";
    let cases = [
        at(Ok(1)),
        at(Err(Unmeasured::Work(1 << 31))),
        at(Err(Unmeasured::Unread(why.into()))),
    ];
    let got: Vec<(usize, u8)> = cases
        .iter()
        .map(|v| v.to_report())
        .map(|r| (r.blocks, r.state as u8))
        .collect();
    assert_eq!(got, [(1, 0), (4, 1), (4, 2)]);
    let words: Vec<String> = cases[1..]
        .iter()
        .filter_map(|v| v.novel.as_ref().err())
        .map(Unmeasured::words)
        .collect();
    assert_eq!(
        words,
        [format!("cap_work: {}", 1u64 << 31), why.to_string()]
    );
}
