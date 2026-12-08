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
    let f = measure(&pairs);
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
