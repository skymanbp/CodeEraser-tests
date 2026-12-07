//! The residue exam's instruction leg (plan v2.36 step 2; the exam is
//! contracts/eval/residue-cases-v1.json): every case whose row is
//! instructed-remove or instructed-avoid, read through the product's
//! own instruction reading (`tombstone::instruct::read`, no index —
//! the hook's `index: none`), yields the key of the case's instructed
//! name; a case that instructs nothing (a keep sentence, a bare
//! referent) yields no name. Each prompt is read alone; revoking across
//! two prompts of a session is the hook's (step 2's later leg), so the
//! revoking case reads its first prompt's name here. A case that has a
//! commit subject instead of prompts has its subject read: the same
//! text reading, the commit-title route being step 3's.

use codeeraser::tombstone::Policy;
use codeeraser::tombstone::instruct::{Declared, read};
use codeeraser::tombstone::names::key;
use serde_json::Value;

/// Each instructed case's expected name, `-` for none: `id spelling`.
const EXPECT: &str = "
i01 树上的猴子
i02 shipping_fee
i03 树上的猴子
i04 -
i05 -
i06 shipping_fee
r01 retry
r02 retry
r03 retry
s01 export_csv
s02 export_csv
";

/// No index: the reading a repository without `.ce/index.db` gets.
struct NoIndex;

impl Declared for NoIndex {
    fn declares(&self, _: u64) -> bool {
        false
    }
    fn any(&self) -> bool {
        false
    }
}

/// The texts a case instructs with: its prompts, or its commit subject.
fn texts(case: &Value) -> Vec<&str> {
    let prompts = case["prompts"].as_array().into_iter().flatten();
    let subject = case["subject"].as_str();
    prompts.filter_map(Value::as_str).chain(subject).collect()
}

#[test]
fn residue_instruct_reads_every_instructed_case() {
    let rows = ["instructed-remove", "instructed-avoid"];
    let cases: Vec<Value> = crate::residue_cases::cases()
        .into_iter()
        .filter(|c| rows.iter().any(|r| c["row"] == *r))
        .collect();
    let listed: Vec<&str> = EXPECT.split_whitespace().step_by(2).collect();
    let ids: Vec<&str> = cases.iter().filter_map(|c| c["id"].as_str()).collect();
    assert_eq!(
        ids, listed,
        "every instructed case has one expectation, in exam order"
    );
    let mut misses = Vec::new();
    for (case, want) in cases
        .iter()
        .zip(EXPECT.split_whitespace().skip(1).step_by(2))
    {
        let readings: Vec<_> = texts(case)
            .iter()
            .map(|t| read(t, &Policy::default(), &NoIndex))
            .collect();
        let names: Vec<_> = readings.iter().flat_map(|r| &r.names).collect();
        let found = names.iter().find(|n| want != "-" && n.key == key(want));
        let hit = if want == "-" {
            names.is_empty()
        } else {
            found.is_some()
        };
        let frames: Vec<(usize, usize)> = readings.iter().map(|r| (r.frames, r.kept)).collect();
        let (kind, shapes) = found.map_or((0, 0), |n| (n.kind, n.shapes));
        println!(
            "{} {}: (frames, kept) per text {frames:?}; kind {kind}; shapes {shapes:04b}; {}",
            case["id"].as_str().unwrap_or("?"),
            case["row"].as_str().unwrap_or("?"),
            if hit { "hit" } else { "MISS" }
        );
        if !hit {
            misses.push(case["id"].clone());
        }
    }
    assert!(
        misses.is_empty(),
        "instructed cases the reading misses: {misses:?}"
    );
}
