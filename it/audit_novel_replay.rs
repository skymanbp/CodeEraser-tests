//! The Stop audit's novelty count over git histories (plan v2.36 step
//! 7, the ledger is docs/FPR-REPLAY.md's last section): of the clone
//! blocks the audit convicts, how many did the change bring? One event
//! = one first-parent commit, its parent playing HEAD and its tree the
//! working side (staged, the way `diff HEAD` reads a session's
//! additions); the audit's own code judges it
//! (`codeeraser::audit::verdict::stop` — the Stop leg's changed set,
//! the config's exclusions, the dedup pipeline, the core's audit/1
//! with the counts table). Measurement only: no tier reads it.
//!
//!   cargo test --release -j 6 --test it -- --ignored audit_novel_replay --nocapture
//!
//! CE_NOVEL_CORPUS=<self|requests|ripgrep> runs one corpus (default:
//! all three); CE_NOVEL_REPO=<checkout> names its clone (default: this
//! repository, or `.ce-eval/corpora/<name>` under it); CE_BLESS=1
//! writes the corpus's row into contracts/eval/audit-novel-v1.json.
//! The windows are pinned here, not by environment: this repository's
//! whole first-parent chain to the lane's base, and the newest 400
//! commits of the two external corpora at the tips the standing
//! replays use.

use crate::audit_novel_gate::{FROZEN, Row};
use crate::common::{chain_of, git, git_out, repo_root};
use codeeraser::audit::verdict;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// `(name, tip, newest-N window)` — ledger order.
pub const WINDOWS: [(&str, &str, Option<usize>); 3] = [
    ("self", "ef9de475f0de8729e5f966d63c16c6d432837a00", None),
    (
        "requests",
        "1f6589ec3a1ee910f9a65cc3ceac60b26677bc0e",
        Some(400),
    ),
    (
        "ripgrep",
        "3fce3b5bb0236da2df6d99672afb8a719642eca7",
        Some(400),
    ),
];

#[test]
#[ignore = "history instrument: walks whole corpora (minutes to an hour)"]
fn audit_novel_replay() {
    let only = std::env::var("CE_NOVEL_CORPUS").ok();
    let mut rows = Vec::new();
    for (name, tip, limit) in WINDOWS {
        if only.as_deref().is_some_and(|o| o != name) {
            continue;
        }
        let row = replay(name, &source(name), tip, limit);
        println!("ROW {}", serde_json::to_string(&row).expect("row"));
        rows.push(row);
    }
    assert!(!rows.is_empty(), "CE_NOVEL_CORPUS names no corpus");
    if std::env::var_os("CE_BLESS").is_some() {
        bless(&rows);
    }
}

/// The corpus's clone: given, or where the standing replays keep it.
fn source(name: &str) -> PathBuf {
    if let Some(p) = std::env::var_os("CE_NOVEL_REPO") {
        return PathBuf::from(p);
    }
    match name {
        "self" => repo_root(),
        _ => repo_root().join(".ce-eval/corpora").join(name),
    }
}

/// One corpus walked in a private clone (the source is never checked
/// out), every event judged, the tally returned as the frozen row.
fn replay(name: &str, src: &Path, tip: &str, limit: Option<usize>) -> Row {
    let shadow = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("audit-novel-{name}"));
    let _ = std::fs::remove_dir_all(&shadow);
    let (ok, out) = git_out(
        Path::new("."),
        &[
            "clone",
            "-q",
            "--no-checkout",
            &src.to_string_lossy(),
            &shadow.to_string_lossy(),
        ],
    );
    assert!(ok, "clone {}: {out}", src.display());
    std::fs::write(shadow.join(".git/info/exclude"), ".ce/\n").expect("exclude .ce");
    let commits = chain_of(&shadow, tip, limit);
    let mut row = Row::new(name, tip, limit);
    let mut why: BTreeMap<String, usize> = BTreeMap::new();
    for (n, pair) in commits.windows(2).enumerate() {
        stage(&shadow, &pair[0], &pair[1]);
        row.add(verdict::stop(&shadow), &mut why);
        if n % 50 == 49 {
            println!("{name}: {} events, {row:?}", n + 1);
        }
    }
    println!("{name}: unread reasons {why:?}");
    let _ = std::fs::remove_dir_all(&shadow);
    row
}

/// The commit's tree in the working tree and the index, HEAD on its
/// parent; leftovers of the previous event cleaned, and a declared
/// submodule's empty directory removed (a missing path is a stale
/// stanza; an empty one is an unseated checkout the walk refuses).
fn stage(shadow: &Path, parent: &str, commit: &str) {
    git(shadow, &["checkout", "-q", "-f", "--detach", commit]);
    git(shadow, &["clean", "-fdq"]);
    git(shadow, &["reset", "-q", "--soft", parent]);
    let (_, paths) = git_out(
        shadow,
        &["config", "-f", ".gitmodules", "--get-regexp", "\\.path$"],
    );
    for rel in paths
        .lines()
        .filter_map(|l| l.split_once(' ').map(|(_, p)| p))
    {
        let _ = std::fs::remove_dir(shadow.join(rel.trim()));
    }
}

/// The corpora's rows into the frozen file, each replacing its own.
fn bless(rows: &[Row]) {
    let path = repo_root().join(FROZEN);
    let mut doc: serde_json::Value = std::fs::read_to_string(&path)
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_else(|| serde_json::json!({"schema": "ce.audit-novel/1", "corpora": []}));
    let mut all: Vec<Row> = serde_json::from_value(doc["corpora"].clone()).expect("rows");
    for r in rows {
        all.retain(|o| o.name != r.name);
        all.push(r.clone());
    }
    all.sort_by_key(|r| WINDOWS.iter().position(|w| w.0 == r.name));
    doc["corpora"] = serde_json::to_value(&all).expect("rows");
    let text = serde_json::to_string_pretty(&doc).expect("doc") + "\n";
    std::fs::write(&path, text).expect("write frozen");
}
