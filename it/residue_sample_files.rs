//! The private-files leg's counting (it/residue_sample.rs
//! `residue_sample_private_files_match_the_record`): what the record says
//! the three private files hold, and what they hold, under one set of
//! names. A name read from the files is kept only when it is one of the
//! instrument's or the exam's own words; anything else counts as `?`.

use crate::residue_replay_parts::strata::STRATA;
use crate::residue_sample::{BASIS, n, row_names};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

/// One private file's bytes and its rows (one JSON object per line).
pub(crate) fn jsonl(dir: &std::path::Path, file: &str) -> (Vec<u8>, Vec<Value>) {
    let bytes = std::fs::read(dir.join(format!("{file}.jsonl"))).expect("a private file");
    let rows = String::from_utf8_lossy(&bytes)
        .lines()
        .map(|l| serde_json::from_str(l).expect("one JSON object per line"))
        .collect();
    (bytes, rows)
}

/// What the record says the private files hold, under the names
/// `counted` uses (a zero count is left out on both sides).
pub(crate) fn expected(doc: &Value) -> BTreeMap<String, u64> {
    let mut out = BTreeMap::new();
    let mut put = |k: String, v: u64| {
        if v > 0 {
            out.insert(k, v);
        }
    };
    let events = n(doc, "sample.events");
    for k in ["event lines", "event ids", "truth lines"] {
        put(k.into(), events);
    }
    put("truth ids = event ids".into(), 1);
    for k in ["session lines", "distinct sessions"] {
        put(k.into(), n(doc, "sample.sessions"));
    }
    put(
        "largest per session".into(),
        n(doc, "sample.largest_per_session"),
    );
    for s in doc["strata"].as_array().expect("strata") {
        put(
            format!("filled.{}", s["name"].as_str().unwrap_or_default()),
            n(s, "filled"),
        );
    }
    for k in ["with_label", "without_label", "unsure_rows", "payload_rows"] {
        put(k.into(), n(doc, &format!("truth.{k}")));
    }
    for b in BASIS {
        put(format!("basis.{b}"), n(doc, &format!("truth.basis.{b}")));
    }
    for row in row_names() {
        let pair = &doc["truth"]["rows"][row];
        put(format!("row.{row}"), pair[0].as_u64().unwrap_or_default());
        put(format!("sure.{row}"), pair[1].as_u64().unwrap_or_default());
    }
    out
}

/// A name from the private files kept only when it is one of `known`;
/// anything else is counted as `?` and never shown.
fn known<'a>(v: &Value, known: impl IntoIterator<Item = &'a str>) -> String {
    let s = v.as_str().unwrap_or_default();
    let hit = known.into_iter().any(|k| k == s);
    if hit { s.to_string() } else { "?".to_string() }
}

/// The counts the private files hold, under `expected`'s names.
pub(crate) fn counted(
    events: &[Value],
    sessions: &[Value],
    truth: &[Value],
) -> BTreeMap<String, u64> {
    let mut out: BTreeMap<String, u64> = BTreeMap::new();
    let mut add = |k: String| *out.entry(k).or_default() += 1;
    let mut ids = BTreeSet::new();
    let mut per: BTreeMap<String, u64> = BTreeMap::new();
    for e in events {
        add("event lines".into());
        ids.insert(e["id"].to_string());
        *per.entry(e["session"].to_string()).or_default() += 1;
        add(format!("filled.{}", known(&e["stratum"], STRATA)));
    }
    sessions.iter().for_each(|_| add("session lines".into()));
    let mut truth_ids = BTreeSet::new();
    for t in truth {
        add("truth lines".into());
        truth_ids.insert(t["id"].to_string());
        truth_row(t, &mut add);
    }
    out.insert("event ids".into(), ids.len() as u64);
    out.insert("truth ids = event ids".into(), u64::from(truth_ids == ids));
    out.insert("distinct sessions".into(), per.len() as u64);
    let largest = per.values().max().copied().unwrap_or(0);
    out.insert("largest per session".into(), largest);
    out.retain(|_, v| *v > 0);
    out
}

/// One truth line's counts: its label rows, basis and the two marks.
fn truth_row(t: &Value, add: &mut impl FnMut(String)) {
    let labels = t["labels"].as_array().cloned().unwrap_or_default();
    let unsure = t["unsure"] == true;
    add(if labels.is_empty() {
        "without_label"
    } else {
        "with_label"
    }
    .into());
    for l in &labels {
        let row = known(l, row_names());
        add(format!("row.{row}"));
        if !unsure {
            add(format!("sure.{row}"));
        }
    }
    add(format!("basis.{}", known(&t["basis"], BASIS)));
    if unsure {
        add("unsure_rows".into());
    }
    if t["payload"] == true {
        add("payload_rows".into());
    }
}
