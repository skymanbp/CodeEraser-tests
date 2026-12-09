use super::*;
use crate::cancel::wire::Judged;

fn cfg(toml: &str) -> Config {
    toml::from_str(toml).expect(toml)
}

/// The gate: no config and an undeclared table are off; a declared tier
/// arms the class with its budget.
#[test]
fn the_class_is_armed_only_by_a_declared_tier() {
    assert_eq!(armed(None), None);
    assert_eq!(armed(Some(&cfg(""))), None);
    assert_eq!(armed(Some(&cfg("[cancel]\nbudget = 2\n"))), None);
    assert_eq!(
        armed(Some(&cfg("[cancel]\ntier = \"warn\"\nbudget = 2\n"))),
        Some(("warn", Some(2)))
    );
}

/// The measurement keeps each row's file; the feed names the judged
/// sites as `file:line kind` with the per-kind counts, or the reason
/// there is no judgment.
#[test]
fn the_feed_names_each_site_by_its_file() {
    let before = "def f(a, b):\n    t = a + b\n    u = t * 2\n    return u\n";
    let after = "def f(a, b):\n    pass\n";
    let pairs = [
        Pair {
            rel: "a.py",
            lang: Lang::Python,
            before,
            after: before,
        },
        Pair {
            rel: "b.py",
            lang: Lang::Python,
            before,
            after,
        },
    ];
    let f = measure(&pairs, Vec::new());
    assert_eq!(
        (f.measured.rows.len(), f.files.as_slice()),
        (1, &["b.py".to_owned()][..])
    );
    let j = Judged {
        sites: vec![0],
        shell: 1,
        ..Judged::default()
    };
    let feed = f.feed_json(&Ok(j));
    assert_eq!(feed["judged"]["sites"], serde_json::json!(["b.py:1 shell"]));
    assert_eq!(
        (feed["rows"].as_u64(), feed.get("unparsed")),
        (Some(1), None)
    );
    let degraded = f.feed_json(&Err("core unavailable".into()));
    assert_eq!(degraded["judged"]["degraded"], "core unavailable");
}

/// Plan v2.36 step 6: the feed counts every kind; a pair whose flow
/// judgment was given reads it and one given none counts in
/// `flow_unread`; a given judgment is handed out before side first.
#[test]
fn the_feed_counts_every_kind_and_reads_the_given_flow() {
    let before = "def f(a, b):\n    t = a + b\n    return t\n";
    let after = "def f(a, b):\n    t = a + b\n    t = 0\n    return t\n";
    let pair = || Pair {
        rel: "a.py",
        lang: Lang::Python,
        before,
        after,
    };
    let j = Judged {
        switched: 1,
        overridden: 2,
        inverse: 3,
        ..Judged::default()
    };
    let none = measure(&[pair()], Vec::new());
    let feed = none.feed_json(&Ok(j));
    let counts = ["commented", "switched", "overridden", "inverse", "shell"]
        .map(|k| feed["judged"][k].as_u64());
    assert_eq!(counts, [0, 1, 2, 3, 0].map(Some));
    assert_eq!(feed["flow_unread"], 1);
    let dead = crate::cancel::table::finding("dead_store", (2, 2), Some("t"));
    let given = flowed::Findings {
        before: Vec::new(),
        after: vec![dead.clone()],
    };
    let read = measure(&[pair()], vec![Some(Ok(given))]);
    assert_eq!(
        (read.measured.flow_unread, read.measured.rows.len()),
        (0, 1)
    );
    let side = crate::flow::lower::lower_file(before, Lang::Python).expect("lowers");
    let mut ask = flowed::given(Ok(flowed::Findings {
        before: Vec::new(),
        after: vec![dead.clone()],
    }));
    assert_eq!((ask(&side), ask(&side)), (Ok(Vec::new()), Ok(vec![dead])));
}
