use super::*;
use crate::cancel::wire::Judged;

fn cfg(toml: &str) -> Config {
    toml::from_str(toml).expect(toml)
}

/// The gate (plan v2.36 step 7): no config arms nothing; undeclared, the
/// core's factory table — kinds 0 and 2 at deny, budget 0; a declared
/// tier runs every kind at it, `[cancel.kinds]` overrides one kind, and
/// every kind off arms nothing.
#[test]
fn each_kind_is_armed_at_its_tier() {
    let on = |toml: &str| armed(Some(&cfg(toml)));
    let tiers = |t: [Option<&'static str>; 5]| t.to_vec();
    assert_eq!(armed(None), None);
    let factory = on("").expect("the factory arms");
    assert_eq!(
        factory,
        Armed {
            tiers: tiers([Some("deny"), None, Some("deny"), None, None]),
            budget: 0,
        }
    );
    assert_eq!((factory.on(), factory.mode()), (On(0b0_0101), "deny"));
    assert_eq!(
        factory.knobs(),
        [[1, 3], [3, 3]],
        "an off kind sends no knob"
    );
    assert_eq!(factory.codes(), [3, 4, 3, 4, 4]);
    let warned = on("[cancel]\ntier = \"warn\"\nbudget = 2\n").expect("armed");
    assert_eq!((warned.tiers, warned.budget), (tiers([Some("warn"); 5]), 2));
    let one = on("[cancel]\ntier = \"off\"\n[cancel.kinds]\nshell = \"observe\"\n").expect("armed");
    assert_eq!(one.tiers, tiers([None, None, None, None, Some("observe")]));
    assert_eq!(
        (one.on(), one.tiers_json()),
        (On(0b1_0000), serde_json::json!({"shell": "observe"}))
    );
    assert_eq!(on("[cancel]\ntier = \"off\"\n"), None, "every kind off");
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
    let f = measure(&pairs, Vec::new(), On::ALL);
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
    let none = measure(&[pair()], Vec::new(), On::ALL);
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
    let read = measure(&[pair()], vec![Some(Ok(given))], On::ALL);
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

/// A kind that is off is not measured: its rows never reach the feed,
/// and kind 4 read alone still finds its site (kind 0 is read for way
/// (h) and its rows dropped).
#[test]
fn an_off_kind_leaves_no_row() {
    let before = "def f(a, b):\n    t = a + b\n    u = t * 2\n    return u\n";
    let after = "def f(a, b):\n    # t = a + b\n    pass\n";
    let pair = Pair {
        rel: "a.py",
        lang: Lang::Python,
        before,
        after,
    };
    let kinds = |on| {
        let f = measure(std::slice::from_ref(&pair), Vec::new(), on);
        f.measured.rows.iter().map(|r| r.kind).collect::<Vec<u8>>()
    };
    assert!(kinds(On::ALL).contains(&0), "{:?}", kinds(On::ALL));
    assert!(!kinds(On(0b1_0000)).contains(&0));
    assert!(kinds(On(0b0_0001)).iter().all(|&k| k == 0));
}
