//! The binding trace (first run in plan v2.36 step 4): what the
//! instruction reading binds, for
//! arbitration (residue_replay_parts/frame_trace.rs traces a prompt,
//! binding_counts.rs counts). Run by hand:
//!
//!   CE_RESIDUE_TRANSCRIPTS=<dir> CE_RESIDUE_BINDINGS_OUT=<private list> \
//!     cargo test --release --test it -- --ignored residue_binding_trace --nocapture
//!
//! Every prompt of the local transcripts is traced and read as the
//! step-2 replay reads it (no index), one private record per sentence
//! (session stem, prompt ordinal, the sentence, keep or not, each frame's
//! entry, kind, bound names with kind and shape, refused spellings and
//! stop reason). A second pass reads the same prompt with the names the
//! session's judged edits so far declare, and the round of step 3 runs
//! with that Declared set at the three lifetimes. Stdout: integers and
//! table names only.

use crate::residue_filters::record;
use crate::residue_replay::walk_list;
use crate::residue_replay_parts::binding_counts::Bindings;
use crate::residue_replay_parts::frame_trace::STOPS;
use crate::residue_replay_parts::round::{Counts, Walk};
use crate::residue_replay_parts::round_extra::Declaring;
use crate::residue_replay_parts::run::{Run, private};
use crate::residue_replay_parts::stream::Event;
use crate::residue_round_controls::{said, written};
use crate::residue_round_replay::{named, print_lifetimes};
use crate::tombstone_replay::tombstone_link;
use codeeraser::tombstone::names::key;
use std::collections::BTreeMap;

#[test]
#[ignore = "private-corpus instrument: run by hand, see the module header"]
fn residue_binding_trace() {
    let Some(mut p) = private("residue_binding_trace", "CE_RESIDUE_BINDINGS_OUT") else {
        return;
    };
    let stem = |p: &std::path::Path| p.file_stem().map(|s| s.to_string_lossy().into_owned());
    let stems: BTreeMap<usize, String> = p
        .list
        .iter()
        .map(|(i, p)| (*i, stem(p).unwrap_or_default()))
        .collect();
    let (mut counts, mut b) = (Counts::default(), Bindings::default());
    walk_list(&p.list, &mut p.tally, |i, merged, _| {
        let mut walk = Walk::new(&mut p.run.link, &mut counts, None);
        walk.extra.declaring = Some(Declaring::default());
        let mut ordinal = 0;
        while let Some((_, e)) = merged.next_event() {
            if let Event::Prompt(text) = &e {
                let d = walk.extra.declaring.as_ref().expect("the second pass");
                b.prompt((&stems[&i], ordinal), text, d, Run::sink(&mut p.run.out));
                ordinal += 1;
            }
            walk.event(e);
        }
        walk.finish();
    });
    p.run.finish();
    print(&b, &counts);
}

fn print(b: &Bindings, c: &Counts) {
    println!(
        "prompts {}, sentences {} (keep {}), frames {}; traced keys disagreeing with the reading {}",
        b.prompts, b.sentences, b.keeps, b.frames, b.mismatch
    );
    println!(
        "names by shape mask (1 quoted, 2 ident, 4 declared, 8 generic): {}",
        masks(&b.by_mask)
    );
    println!(
        "names by kind: remove {}, avoid {}, both {}; sentences with more than one bound name {}",
        b.by_kind[1], b.by_kind[2], b.by_kind[3], b.multi
    );
    println!(
        "frames by stop reason: {}",
        named(&STOPS, &b.stops, " ", ", ")
    );
    println!(
        "second pass (names the session's judged edits declare): prompts read with a non-empty set {} of {}; names newly admitted {}, names whose shape changes {}, names dropped {}",
        b.declared_prompts, b.prompts, b.admitted, b.reshaped, b.dropped
    );
    println!(
        "avoid frames read {}; avoid frames refused as not clause-initial {}; prompts past the sentence cap {} (their avoid frames by the clause rule alone: refused {}, read {})",
        b.avoid_frames, b.not_initial, b.long, b.long_avoid[0], b.long_avoid[1]
    );
    println!(
        "avoid names by shape mask: {}; by prompt size:",
        masks(&b.avoid_by_mask)
    );
    b.sizes.print();
    print_lifetimes(c);
}

/// The non-zero cells of a shape-mask table.
fn masks(by: &[usize; 16]) -> String {
    let cells: Vec<String> = (1..16)
        .filter(|&m| by[m] > 0)
        .map(|m| format!("mask {m}: {}", by[m]))
        .collect();
    cells.join(", ")
}

/// Five prompts: two quoted names in one sentence, an avoided
/// identifier, a plain phrase the declared set names, a one-word plain
/// name only the declared set admits, a two-word plain name the generic
/// floor admits and the non-empty declared set drops.
const PROMPTS: [&str; 5] = [
    "remove `retry_count` and `spare_helper`.",
    "Don't use legacy_api.",
    "remove the totals helper",
    "remove frobnicate",
    "remove the shopping cart",
];

#[test]
fn the_trace_binds_what_the_reading_binds_and_names_its_stops() {
    let mut d = Declaring::default();
    d.0.extend([key("totals_helper"), key("frobnicate")]);
    let mut b = Bindings::default();
    for (i, p) in PROMPTS.iter().enumerate() {
        b.prompt(("control", i), p, &d, None);
    }
    let read = (b.frames, b.multi, b.mismatch, b.declared_prompts);
    let second = (b.admitted, b.reshaped, b.dropped);
    assert_eq!(
        (read, second),
        ((5, 1, 0, 5), (1, 1, 1)),
        "stops {:?}",
        b.stops
    );
    assert_eq!(b.stops, [0, 0, 0, 0, 5, 0, 0, 0]);
    let s = &b.sizes;
    let sizes = (s.prompts, s.frames, s.bindable, b.avoid_frames);
    assert_eq!(sizes, ([5, 0, 0, 0], [5, 0, 0, 0], [3, 0, 0, 0], 1));
    assert_eq!(b.avoid_by_mask[2], 1, "the avoided identifier");
}

/// Prompts of 3, 4, 13 and 41 sentences land in the four size buckets.
#[test]
fn prompts_are_counted_by_size() {
    let mut s = crate::residue_replay_parts::prompt_sizes::Sizes::default();
    for n in [3, 4, 13, 41] {
        s.add(&"One more sentence here. ".repeat(n));
    }
    assert_eq!(s.prompts, [1, 1, 1, 1]);
}

/// One prompt per stop reason a walk can end on (STOPS order): another
/// verb, a plain word after an item, a clause break, the next frame (and
/// the sentence's end after it), leading plain words past `join_max`,
/// an object word walking backward (`把 X 删掉`), a wide frame's own
/// phrase with no walk (`旧接口删掉`): one frame each.
const STOPPED: [&str; 7] = [
    "don't use `beta_two` or use `gamma_three`",
    "remove `alpha_one` quickly",
    "remove `delta_four`, please",
    "remove `eps_five` remove `zeta_six`",
    "remove the very old big green totals helper thing",
    "把 `omega_api` 删掉",
    "旧接口删掉",
];

#[test]
fn every_stop_reason_is_counted() {
    let mut b = Bindings::default();
    for (i, p) in STOPPED.iter().enumerate() {
        b.prompt(("control", i), p, &Declaring::default(), None);
    }
    assert_eq!((b.mismatch, b.stops), (0, [1; 8]));
}

/// The second pass inside the round: an edit declares `frobnicate`, a
/// later prompt removes it by its plain name, a later write says it is
/// gone — a site only with the session's declared set.
#[test]
fn the_declared_pass_binds_a_plain_name_the_session_declared() {
    let rows = [
        written("src/lib.rs", None, "pub fn frobnicate() {}\n").to_vec(),
        vec![said("remove frobnicate")],
        written(
            "notes.md",
            None,
            "# Notes\n\nfrobnicate is no longer needed.\n",
        )
        .to_vec(),
    ]
    .concat();
    let text: String = rows.iter().map(|r| format!("{r}\n")).collect();
    let sites = [false, true].map(|declared| {
        let mut reader = record("binding-trace-control", &text);
        let (mut link, mut counts) = (tombstone_link(), Counts::default());
        let mut walk = Walk::new(&mut link, &mut counts, None);
        walk.extra.declaring = declared.then(Declaring::default);
        walk.drain(|| reader.next_event().map(|(_, e)| e));
        counts.lifetimes[0].sites.total
    });
    assert_eq!(sites, [0, 1]);
}

/// The clause and length counters: an avoid frame a subject stands before is
/// counted, not read; a prompt past the sentence cap is counted and
/// yields no frame.
#[test]
fn refused_avoid_frames_and_long_prompts_are_counted() {
    let mut b = Bindings::default();
    let none = Declaring::default();
    b.prompt(("control", 0), "we do not use `beta_two`", &none, None);
    b.prompt(
        ("control", 1),
        &"Don't use `gamma_three`. We do not use `delta_four`. ".repeat(7),
        &none,
        None,
    );
    let counts = (b.frames, b.not_initial, b.long, b.mismatch);
    assert_eq!(counts, (0, 1, 1, 0));
    assert_eq!(b.long_avoid, [7, 7], "the long prompt's avoid frames");
}
