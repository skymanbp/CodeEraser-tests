//! Positive controls for the cancel replay (plan v2.36 step 5 part B):
//! one planted site per kind, counted by both routes through the
//! instrument's own code with a real core link — the public route's
//! `commit` over a scratch history, the private route's `Edits::edit`
//! over a record written here in the format its stream reader parses.

use crate::common;
use crate::residue_cancel_replay::{Edits, Stratum, cancel_link, commit, sampled};
use crate::residue_filters::record;
use crate::residue_replay_parts::cancel::{Lists, Tally};
use crate::residue_replay_parts::stream::Event;
use crate::residue_round_controls::written;

/// Kind 0: a function commented out line by line.
const COMMENTED: [&str; 3] = [
    "src/lib.rs",
    "pub fn keep() -> u32 {\n    1\n}\n\npub fn spare(rows: &[u32]) -> u32 {\n    let total: u32 = rows.iter().sum();\n    total * 2\n}\n",
    "pub fn keep() -> u32 {\n    1\n}\n\n// pub fn spare(rows: &[u32]) -> u32 {\n//     let total: u32 = rows.iter().sum();\n//     total * 2\n// }\n",
];

/// Kind 4: a body hollowed to `pass`.
const SHELL: [&str; 3] = [
    "shop/pricing.py",
    "def total(items, rate):\n    subtotal = sum(item.price for item in items)\n    return subtotal * rate\n",
    "def total(items, rate):\n    pass\n",
];

/// The planted pair as a commit of a scratch history: (sites, candidates).
fn by_commit([path, before, after]: [&str; 3], name: &str) -> ([usize; 2], [usize; 2]) {
    let dir = common::tmp(name);
    common::write_doc(&dir, &format!("--- {path}\n{before}"));
    common::init_and_commit(&dir, "seed");
    common::write_doc(&dir, &format!("--- {path}\n{after}"));
    common::commit_all(&dir, "plant");
    let sha = common::first_parent(&dir, "HEAD").remove(0);
    let mut t = Tally::default();
    assert!(commit(
        &dir,
        &sha,
        &mut cancel_link(),
        &mut t,
        &mut Lists::default()
    ));
    (t.sites, t.candidates)
}

/// The planted pair as one Write in a record: (sites, candidates).
fn by_edit([path, before, after]: [&str; 3], name: &str) -> ([usize; 2], [usize; 2]) {
    let text: String = written(path, Some(before), after)
        .iter()
        .map(|r| format!("{r}\n"))
        .collect();
    let mut reader = record(name, &text);
    let (mut link, mut edits) = (cancel_link(), Edits::default());
    while let Some((_, event)) = reader.next_event() {
        if let Event::Edit(e) = event {
            edits.edit(&e, &mut link, &mut Lists::default(), &mut Lists::default());
        }
    }
    (edits.whole.sites, edits.whole.candidates)
}

/// Each kind's planted pair, (sites, candidates) by kind, counted the
/// same by both routes.
#[test]
fn both_routes_count_a_planted_site_of_each_kind() {
    let planted = [(COMMENTED, "commented", [1, 0]), (SHELL, "shell", [0, 1])];
    for (pair, name, want) in planted {
        let name = format!("cancel-control-{name}");
        assert_eq!(by_commit(pair, &name), (want, want), "{name} by commit");
        assert_eq!(by_edit(pair, &name), (want, want), "{name} by edit");
    }
}

/// The sample route: the planted shell pair as a whole sampled event
/// labelled `other`, then as a fragment event.
#[test]
fn the_sample_route_counts_a_planted_site_by_mode_and_label() {
    let [path, before, after] = SHELL;
    let event = |mode: &str| {
        serde_json::json!({"id": "e", "stratum": "shell", "mode": mode, "path": path,
            "before": before, "after": after})
    };
    let truth = serde_json::json!({"id": "e", "labels": ["other"], "unsure": false});
    let (mut link, mut s): (_, Stratum) = (cancel_link(), [0; 7]);
    sampled(&event("whole"), &truth, &mut link, &mut s, &mut None);
    sampled(&event("fragment"), &truth, &mut link, &mut s, &mut None);
    assert_eq!(s, [2, 0, 1, 0, 1, 2, 0]);
}
