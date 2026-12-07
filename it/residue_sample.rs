//! The frozen residue sample's gate (plan v2.36 step 1, second half;
//! the record is contracts/eval/residue-sample-v1.json, the design
//! docs/reference/residue-track.md §7). The sample itself stays on the
//! owner's machine; the tracked record holds aggregate integers, the
//! SHA-256 of the three private files and a few fixed words. Three legs:
//!
//! - arithmetic: every total equals its parts, every stratum matches
//!   the instrument's own names, targets and caps (strata.rs), the
//!   labelling, arbitration and truth counts close on the sample;
//! - integers and digests only: every leaf of the record is an integer
//!   ≥ 0 or a string at one of the named places;
//! - private files (ignored, run by hand): with `CE_RESIDUE_SAMPLE`
//!   naming the private folder, the three files' digests and every
//!   count are recomputed and compared. It prints one line of integers
//!   and never a field's text.

use crate::residue_cases::{CANCEL_ROWS, TOMBSTONE_ROWS};
use crate::residue_replay_parts::filters::FILTERS;
use crate::residue_replay_parts::strata::{CAP, K, STRATA};
use crate::residue_sample_files::{counted, expected, jsonl};
use codeeraser::update::apply::hex;
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::collections::BTreeSet;

const RECORD: &str = "contracts/eval/residue-sample-v1.json";
const SCHEMA: &str = "ce.residue-sample/1";
/// The neutral labels the record calls the draw's exclusions by.
const EXCLUSIONS: [&str; 3] = [
    "this repository",
    "the owner's personal archive",
    "four projects that hold copies of it",
];
/// The places a string may stand (`[]` = any array element).
const STRING_PLACES: &str = "schema|frozen|leg|instrument|sha256.events|sha256.sessions|sha256.truth|strata[].name|corpus.exclusions[]";
/// The truth basis kinds and the private files, in the record's order.
pub(crate) const BASIS: [&str; 4] = ["agreed", "checked", "arbitrated", "overturned"];
const FILES: [&str; 3] = ["events", "sessions", "truth"];

fn record() -> Value {
    let path = crate::common::repo_root().join(RECORD);
    serde_json::from_str(&std::fs::read_to_string(&path).expect(RECORD)).expect(RECORD)
}

/// The integer at a dotted path of the record.
pub(crate) fn n(doc: &Value, path: &str) -> u64 {
    let pointer = format!("/{}", path.replace('.', "/"));
    doc.pointer(&pointer)
        .and_then(Value::as_u64)
        .unwrap_or_else(|| panic!("{RECORD}: {path} is not an integer"))
}

fn is_hex(s: &str, len: usize) -> bool {
    s.len() == len && s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

/// The ten exam rows and `other`: the keys `truth.rows` must have.
pub(crate) fn row_names() -> BTreeSet<&'static str> {
    TOMBSTONE_ROWS
        .iter()
        .chain(&CANCEL_ROWS)
        .copied()
        .chain(["other"])
        .collect()
}

#[test]
fn residue_sample_record_holds_its_own_arithmetic() {
    let doc = record();
    assert_eq!(doc["schema"], SCHEMA, "{RECORD}: schema");
    let frozen = doc["frozen"].as_str().unwrap_or_default();
    let date = frozen.bytes().enumerate().all(|(i, b)| match i {
        4 | 7 => b == b'-',
        _ => b.is_ascii_digit(),
    });
    assert!(frozen.len() == 10 && date, "{RECORD}: frozen is YYYY-MM-DD");
    let instrument = doc["instrument"].as_str().unwrap_or_default();
    assert!(is_hex(instrument, 40), "{RECORD}: instrument is 40 hex");
    for f in FILES {
        let digest = doc["sha256"][f].as_str().unwrap_or_default();
        assert!(is_hex(digest, 64), "{RECORD}: sha256.{f} is 64 hex");
    }
    population_and_strata(&doc);
    labelling(&doc);
    truth(&doc);
}

fn population_and_strata(doc: &Value) {
    let cells = [
        "whole_main",
        "whole_subagent",
        "fragment_main",
        "fragment_subagent",
    ];
    let total = n(doc, "population.total");
    let sum: u64 = cells
        .iter()
        .map(|c| n(doc, &format!("population.{c}")))
        .sum();
    assert_eq!(total, sum, "population.total = its four cells");
    assert!(n(doc, "filters_admit.commented_broad") <= total);
    let strata = doc["strata"].as_array().expect("strata");
    assert_eq!(strata.len(), STRATA.len(), "one entry per stratum");
    let mut filled = 0;
    for (i, s) in strata.iter().enumerate() {
        let at = |k: &str| n(s, k);
        assert_eq!(
            (s["name"].as_str(), at("target"), at("cap")),
            (Some(STRATA[i]), K[i] as u64, CAP[i] as u64),
            "stratum {i}: name, target and cap = the instrument's"
        );
        let bound = match i {
            0 => total,
            _ => n(doc, &format!("filters_admit.{}", FILTERS[i - 1])),
        };
        assert!(
            at("filled") <= at("target") && at("filled") <= bound,
            "stratum {i} filled"
        );
        filled += at("filled");
    }
    let events = n(doc, "sample.events");
    assert_eq!(events, filled, "sample.events = the strata filled");
    let sessions = n(doc, "population.sessions_with_population");
    assert!(n(doc, "sample.sessions") <= sessions);
    let caps: u64 = CAP.iter().map(|&c| c as u64).sum();
    assert!(n(doc, "sample.largest_per_session") <= caps);
}

fn labelling(doc: &Value) {
    let l = |k: &str| n(doc, &format!("labelling.{k}"));
    let events = n(doc, "sample.events");
    assert_eq!((l("labelled_a"), l("labelled_b")), (events, events));
    assert_eq!(l("agreed") + l("differ"), events, "agreed + differ");
    assert_eq!(l("a_only") + l("b_only") + l("both_differ"), l("differ"));
    assert!(l("agreed_with_label") <= l("agreed"));
    let a = |k: &str| n(doc, &format!("arbitration.{k}"));
    assert_eq!(a("rulings"), l("differ"), "one ruling per difference");
    assert_eq!(a("positives_read"), l("agreed_with_label"));
    assert!(a("positives_overturned") <= a("positives_read"));
    assert!(a("negatives_overturned") <= a("negatives_read"));
}

fn truth(doc: &Value) {
    let t = |k: &str| n(doc, &format!("truth.{k}"));
    let a = |k: &str| n(doc, &format!("arbitration.{k}"));
    let events = n(doc, "sample.events");
    assert_eq!(t("with_label") + t("without_label"), events);
    let basis: u64 = BASIS.iter().map(|b| t(&format!("basis.{b}"))).sum();
    assert_eq!(basis, events, "the basis covers the sample");
    assert_eq!(t("basis.arbitrated"), n(doc, "labelling.differ"));
    let overturned = a("positives_overturned") + a("negatives_overturned");
    assert_eq!(t("basis.overturned"), overturned);
    let read = a("positives_read") + a("negatives_read");
    assert_eq!(t("basis.checked"), read - overturned);
    assert!(t("unsure_rows") <= events && t("payload_rows") <= events);
    let rows = doc["truth"]["rows"].as_object().expect("truth.rows");
    let keys: BTreeSet<&str> = rows.keys().map(String::as_str).collect();
    assert_eq!(
        keys,
        row_names(),
        "truth.rows = the ten exam rows and other"
    );
    let mut counted = 0;
    for (row, pair) in rows {
        let [count, sure] = [0, 1].map(|i| pair[i].as_u64().expect("an integer pair"));
        assert!(sure <= count && count <= t("with_label"), "row {row}");
        counted += count;
    }
    assert!(counted >= t("with_label"), "every labelled event has a row");
}

/// Every leaf that is neither an integer ≥ 0 nor a string at an allowed
/// place, by its path.
fn stray_leaves(v: &Value, path: &str, out: &mut Vec<String>) {
    let join = |k: &str| {
        if path.is_empty() {
            k.to_string()
        } else {
            format!("{path}.{k}")
        }
    };
    match v {
        Value::Object(map) => map.iter().for_each(|(k, x)| stray_leaves(x, &join(k), out)),
        Value::Array(xs) => {
            for (i, x) in xs.iter().enumerate() {
                stray_leaves(x, &format!("{path}[{i}]"), out);
            }
        }
        Value::Number(x) if x.is_u64() => {}
        Value::String(_) if allowed(path) => {}
        _ => out.push(path.to_string()),
    }
}

/// A path with its array indices folded to `[]`, against STRING_PLACES.
fn allowed(path: &str) -> bool {
    let mut folded = String::new();
    let mut digits = false;
    for c in path.chars() {
        if c == '[' {
            digits = true;
            folded.push_str("[]");
        } else if c == ']' {
            digits = false;
        } else if !digits {
            folded.push(c);
        }
    }
    STRING_PLACES.split('|').any(|p| p == folded)
}

#[test]
fn residue_sample_record_is_integers_and_digests_only() {
    let doc = record();
    let mut stray = Vec::new();
    stray_leaves(&doc, "", &mut stray);
    assert!(
        stray.is_empty(),
        "{RECORD}: leaves that are not integers or allowed strings: {stray:?}"
    );
    assert_eq!(
        doc["corpus"]["exclusions"],
        serde_json::json!(EXCLUSIONS),
        "{RECORD}: exclusions"
    );
}

#[test]
#[ignore = "private sample files: run by hand, see the module header"]
fn residue_sample_private_files_match_the_record() {
    let Some(dir) = std::env::var_os("CE_RESIDUE_SAMPLE") else {
        println!("residue_sample: CE_RESIDUE_SAMPLE is unset; the private-files leg is skipped");
        return;
    };
    let dir = std::path::PathBuf::from(dir);
    let doc = record();
    let mut digests = 0;
    let [events, sessions, truth] = FILES.map(|f| {
        let (bytes, rows) = jsonl(&dir, f);
        let want = doc["sha256"][f].as_str().unwrap_or_default();
        digests += u64::from(hex(&Sha256::digest(&bytes)) == want);
        rows
    });
    let got = counted(&events, &sessions, &truth);
    let values: Vec<u64> = got.values().copied().collect();
    println!("residue sample files: digests equal {digests} of 3; counts {values:?}");
    assert_eq!(digests, 3, "the three digests equal the record's");
    assert_eq!(
        got,
        expected(&doc),
        "the private files' counts = the record's"
    );
}
