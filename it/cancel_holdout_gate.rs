//! The cancel holdout record's EXECUTOR (plan v2.36 step 6; modelled on
//! the language ledger's, it/fpr_lang_gate.rs): the frozen record
//! contracts/eval/cancel-holdout-v1.json holds, per public corpus and
//! slice, the window and its events, and per independent reading every
//! site with the main session's verdict — a false one naming the near
//! miss that now carries it. The always-on leg recomputes every total
//! from those rows and checks the per-kind record docs/FPR-RESIDUE.md
//! quotes; the ignored leg re-reads one corpus slice when its clone is
//! given and compares site identities with the record's true sites.

use crate::residue_cancel_holdout::slice_of;
use crate::residue_cancel_replay::walk;
use crate::residue_replay_parts::run::{Public, Run};
use crate::tombstone_replay::tombstone_link;
use serde_json::Value;
use std::collections::BTreeSet;

const RECORD: &str = "contracts/eval/cancel-holdout-v1.json";

/// The near misses a false site may name: the definitions this step
/// wrote from the holdout's false sites (cancel::Measured).
const RULINGS: [&str; 7] = [
    "run_indirect",
    "guard_carried",
    "redefined_used",
    "store_unread",
    "bare_difference",
    "initialized",
    "raiser_kept",
];

fn record() -> Value {
    let text = std::fs::read_to_string(crate::common::repo_root().join(RECORD)).expect(RECORD);
    serde_json::from_str(&text).expect("the record parses")
}

fn int(v: &Value) -> u64 {
    v.as_u64().expect("an integer")
}

/// Every site of the record with its slice.
fn sites(r: &Value) -> Vec<(u64, &Value)> {
    let readings = r["readings"].as_array().expect("readings");
    readings
        .iter()
        .flat_map(|g| {
            let slice = int(&g["slice"]);
            g["sites"]
                .as_array()
                .expect("sites")
                .iter()
                .map(move |s| (slice, s))
        })
        .collect()
}

/// The events of each slice, summed over the corpora that read it.
fn slice_events(r: &Value) -> [u64; 3] {
    let mut out = [0; 3];
    for c in r["corpora"].as_array().expect("corpora") {
        for s in c["slices"].as_array().expect("slices") {
            out[int(&s["slice"]) as usize - 1] += int(&s["events"]);
        }
    }
    out
}

/// One site's shape: a kind the class has, a way that kind has, a
/// verdict, and a ruling exactly when it is false — on a slice the
/// kind's definitions were written from.
fn site_shape(r: &Value, slice: u64, s: &Value) {
    let kinds = r["kinds"].as_array().expect("kinds");
    let kind = int(&s["kind"]) as usize;
    let name = kinds[kind].as_str().expect("a kind name");
    let way = s["way"].as_str().expect("a way");
    let ways = ["", "gu", "dn", "ac", "hp"][kind];
    assert!(
        way.is_empty() == ways.is_empty() && ways.contains(way),
        "{s}: kind {name} has no way {way:?}"
    );
    let ruling = s.get("ruling").and_then(Value::as_str);
    match s["verdict"].as_str() {
        Some("true") => assert!(ruling.is_none(), "{s}: a true site names no ruling"),
        Some("false") => {
            assert!(
                RULINGS.contains(&ruling.unwrap_or("")),
                "{s}: a false site names its ruling"
            );
            let after = r["definition_after"][name]
                .as_array()
                .expect("definition_after");
            assert!(
                after.iter().any(|x| int(x) == slice),
                "{s}: a false site on slice {slice} without a definition written from it"
            );
        }
        _ => panic!("{s}: verdict is true or false"),
    }
}

/// The record of one kind under its final definition: the slices read
/// after the last definition written from a reading.
fn final_reading(r: &Value, kind: usize, name: &str) -> [u64; 3] {
    let last = r["definition_after"][name]
        .as_array()
        .expect("definition_after");
    let last = last.iter().map(int).max().unwrap_or(0);
    let events: u64 = (last + 1..=3)
        .map(|s| slice_events(r)[s as usize - 1])
        .sum();
    let mine = sites(r)
        .into_iter()
        .filter(|(slice, s)| *slice > last && int(&s["kind"]) == kind as u64);
    let (all, good) = mine.fold((0, 0), |(a, g), (_, s)| {
        (a + 1, g + u64::from(s["verdict"] == "true"))
    });
    [all, good, events]
}

/// Every total recomputed from the rows: the slices' events, each
/// site's shape, the re-read counts (a slice's true sites), and the
/// per-kind record.
#[test]
fn the_holdout_record_adds_up_from_its_rows() {
    let r = record();
    assert_eq!(r["schema"], "ce.cancel-holdout/1");
    assert_eq!(slice_events(&r), [2433, 2214, 2000]);
    for (slice, s) in sites(&r) {
        site_shape(&r, slice, s);
    }
    for g in r["rereads"].as_array().expect("rereads") {
        let slice = int(&g["slice"]);
        let good = sites(&r)
            .iter()
            .filter(|(n, s)| *n == slice && s["verdict"] == "true")
            .count();
        assert_eq!(
            int(&g["sites"]),
            good as u64,
            "re-read {g}: the slice's true sites"
        );
    }
    let kinds = r["kinds"].as_array().expect("kinds");
    for (kind, name) in kinds.iter().enumerate() {
        let name = name.as_str().expect("a kind name");
        let row = &r["record"][name];
        let want = [&row["sites"], &row["true"], &row["events"]].map(int);
        assert_eq!(
            final_reading(&r, kind, name),
            want,
            "{name}: the per-kind record"
        );
    }
}

/// One corpus slice read again by the holdout's own walk, its sites
/// compared with the record's true sites by identity:
/// CE_CANCEL_GATE_CLONES=<clones> CE_CANCEL_GATE_CORPUS=<corpus>
/// [CE_CANCEL_GATE_SLICE=<n>].
#[test]
#[ignore = "re-reads a public corpus: run by hand with its clone, see above"]
fn a_holdout_slice_reads_its_true_sites_again() {
    let base = std::env::var_os("CE_CANCEL_GATE_CLONES").expect("CE_CANCEL_GATE_CLONES");
    let name = std::env::var("CE_CANCEL_GATE_CORPUS").expect("CE_CANCEL_GATE_CORPUS");
    let slice: u64 = std::env::var("CE_CANCEL_GATE_SLICE").map_or(1, |s| s.parse().expect("n"));
    let list = crate::common::tmp(&format!("cancel-gate-{name}-{slice}")).join("sites.jsonl");
    let (root, tip, shas) = slice_of(std::path::Path::new(&base), &name, slice as usize);
    let out = std::io::BufWriter::new(std::fs::File::create(&list).expect("the list"));
    let run = Run {
        link: tombstone_link(),
        out: Some(out),
    };
    walk(Public { run, root, shas }, &tip);
    let read = std::fs::read_to_string(&list).expect("the list");
    let got: BTreeSet<_> = read
        .lines()
        .map(|l| ident(&serde_json::from_str(l).expect("a site"), "at"))
        .collect();
    let r = record();
    let want: BTreeSet<_> = sites(&r)
        .into_iter()
        .filter(|(n, s)| *n == slice && s["corpus"] == name.as_str() && s["verdict"] == "true")
        .map(|(_, s)| ident(s, "commit"))
        .collect();
    assert_eq!(got, want, "{name} slice {slice}: the sites read again");
}

/// A site's identity: commit (under `commit`), path, line, kind.
fn ident(s: &Value, commit: &str) -> (String, String, u64, u64) {
    let text = |k: &str| s[k].as_str().unwrap_or_default().to_owned();
    (text(commit), text("path"), int(&s["line"]), int(&s["kind"]))
}
