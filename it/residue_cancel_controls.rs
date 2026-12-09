//! Positive controls for the cancel replay (plan v2.36 steps 5 and 6,
//! part B): one planted site per kind, counted by both routes through the
//! instrument's own code with a real core link — the public route's
//! `commit` over a scratch history, the private route's `Edits::edit`
//! over a record written here in the format its stream reader parses.

use crate::common;
use crate::residue_cancel_replay::{Edits, Stratum, cancel_link, commit, sampled, six_of};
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

/// Kind 1 way (g): existing lines wrapped in a new `if False:`.
const SWITCHED: [&str; 3] = [
    "shop/pricing.py",
    "def total(items, rate):\n    subtotal = sum(item.price for item in items)\n    return subtotal * rate\n",
    "def total(items, rate):\n    if False:\n        subtotal = sum(item.price for item in items)\n    return subtotal * rate\n",
];

/// Kind 2 way (d): a kept store overwritten by an added one before any read.
const OVERRIDDEN: [&str; 3] = [
    "shop/pricing.py",
    "def total(items):\n    rate = lookup(items)\n    return sum(items) * rate\n",
    "def total(items):\n    rate = lookup(items)\n    rate = 0.2\n    return sum(items) * rate\n",
];

/// Kind 3 way (c): a kept `+=` undone by an added `-=`.
const INVERSE: [&str; 3] = [
    "shop/pricing.py",
    "def fees(surcharge, discount):\n    surcharge += discount\n    return surcharge\n",
    "def fees(surcharge, discount):\n    surcharge += discount\n    surcharge -= discount\n    return surcharge\n",
];

/// Kinds 0 and 4 of one tally: (sites, candidates).
fn kinds_0_4(t: Tally) -> ([usize; 2], [usize; 2]) {
    (t.sites, t.candidates)
}

/// The planted pair as a commit of a scratch history: (sites, candidates).
fn by_commit(pair: [&str; 3], name: &str) -> ([usize; 2], [usize; 2]) {
    kinds_0_4(tally_by_commit(pair, name))
}

/// The planted pair as a commit of a scratch history: its tally.
fn tally_by_commit([path, before, after]: [&str; 3], name: &str) -> Tally {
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
    t
}

/// The planted pair as one Write in a record: (sites, candidates).
fn by_edit(pair: [&str; 3], name: &str) -> ([usize; 2], [usize; 2]) {
    kinds_0_4(tally_by_edit(pair, name))
}

/// The planted pair as one Write in a record: its whole edits' tally.
fn tally_by_edit(pair: [&str; 3], name: &str) -> Tally {
    let [path, before, after] = pair;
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
    edits.whole
}

/// One tally's kinds 1-3: (sites by kind, candidates by kind).
fn six(t: &Tally) -> ([usize; 3], [usize; 3]) {
    let candidates = t.six.candidates.map(|w| w.iter().flatten().sum());
    (t.six.by_kind(), candidates)
}

/// Kinds 1-3's planted pairs, one site and one candidate of their own
/// kind each, counted the same by both routes.
#[test]
fn both_routes_count_a_planted_site_of_kinds_one_to_three() {
    let planted = [
        (SWITCHED, "switched", [1, 0, 0]),
        (OVERRIDDEN, "overridden", [0, 1, 0]),
        (INVERSE, "inverse", [0, 0, 1]),
    ];
    for (pair, name, want) in planted {
        let name = format!("cancel-control-{name}");
        assert_eq!(
            six(&tally_by_commit(pair, &name)),
            (want, want),
            "{name} by commit"
        );
        assert_eq!(
            six(&tally_by_edit(pair, &name)),
            (want, want),
            "{name} by edit"
        );
    }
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

/// A planted pair as one sampled event of the `shell` stratum.
fn event([path, before, after]: [&str; 3], mode: &str) -> serde_json::Value {
    serde_json::json!({"id": "e", "stratum": "shell", "mode": mode, "path": path,
        "before": before, "after": after})
}

/// The sample route: the planted shell pair as a whole sampled event
/// labelled `other`, then as a fragment event.
#[test]
fn the_sample_route_counts_a_planted_site_by_mode_and_label() {
    let event = |mode: &str| event(SHELL, mode);
    let truth = serde_json::json!({"id": "e", "labels": ["other"], "unsure": false});
    let (mut link, mut s): (_, Stratum) = (cancel_link(), [0; 7]);
    sampled(&event("whole"), &truth, &mut link, &mut s, &mut None);
    sampled(&event("fragment"), &truth, &mut link, &mut s, &mut None);
    assert_eq!(s, [2, 0, 1, 0, 1, 2, 0]);
}

/// The sample route for kinds 1-3: the planted inverse pair as a whole
/// event, then as a fragment event.
#[test]
fn the_sample_route_counts_kinds_one_to_three_by_mode() {
    let truth = serde_json::json!({"id": "e", "labels": [], "unsure": false});
    let (mut link, mut s, mut k): (_, Stratum, [usize; 6]) = (cancel_link(), [0; 7], [0; 6]);
    for mode in ["whole", "fragment"] {
        let e = event(INVERSE, mode);
        let t = sampled(&e, &truth, &mut link, &mut s, &mut None);
        six_of(&e, &t, &mut k);
    }
    assert_eq!(k, [0, 0, 1, 0, 0, 1]);
}
