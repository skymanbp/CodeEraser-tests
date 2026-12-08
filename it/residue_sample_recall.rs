//! Sample recall (first run in plan v2.36 step 4): the frozen residue
//! sample (v1) under the
//! shipped rules (residue_replay_parts/sample_recall.rs has the rules of
//! the reading). Run by hand:
//!
//!   CE_RESIDUE_SAMPLE_DIR=<the private sample folder> \
//!   CE_RESIDUE_SAMPLE_OUT=<private list> \
//!     cargo test --release --test it -- --ignored residue_sample_recall --nocapture
//!
//! The three private files must be the ones contracts/eval/residue-
//! sample-v1.json froze (SHA-256 checked). Stdout carries integers only;
//! the list (one line per site and per no-site labelled event: event id,
//! truth row, reason or row integers) goes to CE_RESIDUE_SAMPLE_OUT.

use crate::residue_replay::sha256_hex;
use crate::residue_replay_parts::round::{flush, private_list};
use crate::residue_replay_parts::sample_recall::{
    GROUPS, Group, Measured, Positive, REASONS, SOURCES, lines_before, measure, positive, row_ints,
    rows,
};
use crate::tombstone_replay::tombstone_link;
use codeeraser::corelink::Link;
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::io::Write;
use std::path::Path;

/// What one run over a sample folder counts.
#[derive(Default)]
struct Report {
    groups: [Group; 6],
    positive: Option<Positive>,
    skipped: usize,
}

/// Every event of `dir` (events / truth / sessions, same order) through
/// the shipped rules; the private list, when given, gets its lines.
fn run(dir: &Path, link: &mut Link, mut out: Option<&mut dyn Write>) -> Report {
    let events = rows(&dir.join("events.jsonl"));
    let truth = rows(&dir.join("truth.jsonl"));
    assert_eq!(events.len(), truth.len(), "events and truth pair up");
    let sessions: BTreeMap<u64, Vec<String>> = rows(&dir.join("sessions.jsonl"))
        .into_iter()
        .map(|s| (s["session"].as_u64().unwrap_or(u64::MAX), prompts(&s)))
        .collect();
    let mut rep = Report::default();
    for (e, t) in events.iter().zip(&truth) {
        assert_eq!(e["id"], t["id"], "truth follows the events' order");
        let said = &sessions[&e["session"].as_u64().unwrap_or(u64::MAX)];
        let n = e["prompts_before"].as_u64().unwrap_or(0) as usize;
        let Some(m) = measure(e, &lines_before(said, n).0, link) else {
            rep.skipped += 1;
            continue;
        };
        for g in crate::residue_replay_parts::sample_recall::groups(t) {
            let why = rep.groups[g].add(e, &m, g != 5);
            if let Some(o) = out.as_mut() {
                listed(*o, e, g, &m, why);
            }
        }
        if t["labels"]
            .as_array()
            .is_some_and(|l| l.contains(&json!("instructed-remove")))
        {
            rep.positive = Some(positive(said, n));
        }
    }
    rep
}

/// One event's private lines in truth row `g`: each site with its row
/// integers, and the no-site reason when one was taken.
fn listed(o: &mut dyn Write, e: &Value, g: usize, m: &Measured, why: Option<usize>) {
    for &i in &m.j.sites {
        let row = json!([e["id"], GROUPS[g], "site", row_ints(&m.f, i)]);
        writeln!(o, "{row}").expect("written");
    }
    if let Some(w) = why {
        writeln!(o, "{}", json!([e["id"], GROUPS[g], REASONS[w]])).expect("written");
    }
}

fn prompts(s: &Value) -> Vec<String> {
    let all = s["prompts"].as_array().into_iter().flatten();
    all.filter_map(|p| p.as_str().map(str::to_string)).collect()
}

/// The private sample folder `CE_RESIDUE_SAMPLE_DIR` names, its `files`
/// checked against the SHA-256 contracts/eval/residue-sample-v1.json
/// froze; None (the leg's skip printed) when the variable is unset.
pub(crate) fn frozen_sample(leg: &str, files: &[&str]) -> Option<std::path::PathBuf> {
    let Some(dir) = std::env::var_os("CE_RESIDUE_SAMPLE_DIR") else {
        println!("{leg}: CE_RESIDUE_SAMPLE_DIR is unset; the leg is skipped");
        return None;
    };
    let dir = std::path::PathBuf::from(dir);
    let record = crate::common::repo_root().join("contracts/eval/residue-sample-v1.json");
    let doc: Value = serde_json::from_str(&std::fs::read_to_string(record).expect("the record"))
        .expect("the record parses");
    for f in files {
        let got = sha256_hex(&dir.join(format!("{f}.jsonl")));
        assert_eq!(
            doc["sha256"][f].as_str(),
            Some(got.as_str()),
            "{f} is not the frozen file"
        );
    }
    Some(dir)
}

#[test]
#[ignore = "private-sample instrument: run by hand, see the module header"]
fn residue_sample_recall() {
    let leg = "residue_sample_recall";
    let Some(dir) = frozen_sample(leg, &["events", "sessions", "truth"]) else {
        return;
    };
    let dir = dir.as_path();
    let mut out = private_list("CE_RESIDUE_SAMPLE_OUT");
    let mut link = tombstone_link();
    let rep = run(dir, &mut link, out.as_mut().map(|w| w as &mut dyn Write));
    flush(&mut out);
    print(&rep);
}

fn print(rep: &Report) {
    println!("events skipped (no judged language) {}", rep.skipped);
    for (name, g) in GROUPS.iter().zip(&rep.groups) {
        let sources: Vec<String> = SOURCES
            .iter()
            .zip(g.by_source)
            .map(|(s, n)| format!("{s} {n}"))
            .collect();
        println!(
            "{name}: events {}, with a site {}; sites by source: {}",
            g.events,
            g.with_site,
            sources.join(", ")
        );
        if *name != "unlabelled" {
            let reasons: Vec<String> = REASONS
                .iter()
                .zip(g.reasons)
                .map(|(r, n)| format!("{r} {n}"))
                .collect();
            let no_site = g.events - g.with_site;
            println!(
                "  no site {no_site}, by first reason: {}",
                reasons.join(", ")
            );
        }
    }
    print_positive(rep.positive.as_ref());
}

fn print_positive(p: Option<&Positive>) {
    let Some(p) = p else {
        println!("instructed-remove positive: not met");
        return;
    };
    println!(
        "instructed-remove positive: prompts before it {}, frames read in them {}, remove names read {}, remove keys live over the whole session {}",
        p.prompts_before,
        p.frames,
        p.remove_names,
        p.keys.len()
    );
    for [age, shapes, two, twenty, whole] in &p.keys {
        println!(
            "  key: age in prompts {age}, shape mask {shapes}, binds at the shipped lifetime {two}, at 20 prompts {twenty}, over the whole session {whole}"
        );
    }
}

/// The three files of a sample folder, one JSON row a line.
fn folder(dir: &Path, files: [&[Value]; 3]) {
    for (name, list) in ["events", "truth", "sessions"].iter().zip(files) {
        let text: String = list.iter().map(|r| format!("{r}\n")).collect();
        std::fs::write(dir.join(format!("{name}.jsonl")), text).expect("written");
    }
}

/// The synthetic events: an instructed-remove site (`a`), a fragment
/// (`b`), an event that precedes every prompt so no name reaches it
/// (`c`), an erased site (`d`).
fn control_events() -> Vec<Value> {
    let ev = |id: &str, mode: &str, path: &str, before: &str, after: &str| {
        json!({"id": id, "session": 0, "prompts_before": 1, "mode": mode, "path": path,
               "union": [], "before": before, "after": after})
    };
    let mut events = vec![
        ev(
            "a",
            "whole",
            "notes.md",
            "# Notes\n",
            "# Notes\n\nretry_count is no longer needed.\n",
        ),
        ev("b", "fragment", "notes.md", "a\n", "b\n"),
        ev("c", "whole", "notes.md", "x\n", "y\n"),
        ev(
            "d",
            "whole",
            "src/lib.rs",
            "pub fn old_helper() {}\n",
            "// old_helper was removed.\n",
        ),
    ];
    events[2]["prompts_before"] = json!(0);
    events
}

/// A synthetic sample folder: the control events labelled instructed-
/// remove, erased-prose, other and none.
#[test]
fn the_sample_reading_counts_sites_reasons_and_the_positive() {
    let dir = crate::common::tmp("sample-recall-control");
    let label = |id: &str, l: &[&str]| json!({"id": id, "labels": l, "payload": false});
    let truth = [
        label("a", &["instructed-remove"]),
        label("b", &["erased-prose"]),
        label("c", &["other"]),
        label("d", &[]),
    ];
    let sessions = [json!({"session": 0, "prompts": ["remove `retry_count`"]})];
    folder(&dir, [&control_events(), &truth[..], &sessions[..]]);
    let rep = run(&dir, &mut tombstone_link(), None);
    let g = &rep.groups;
    let read = [
        g[1].with_site,
        g[1].by_source[2],
        g[0].reasons[1],
        g[3].reasons[2],
    ];
    assert_eq!(
        (read, g[5].with_site, g[5].by_source[0]),
        ([1, 1, 1, 1], 1, 1)
    );
    let p = rep.positive.expect("the positive is met");
    assert_eq!(
        (p.frames, p.remove_names, p.keys),
        (1, 1, vec![[0, 1, 1, 1, 1]])
    );
}
