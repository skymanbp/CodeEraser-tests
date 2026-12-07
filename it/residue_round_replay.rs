//! The residue track's first replay round of the instruction source
//! (plan v2.36 step 3): the replay instrument (it/residue_replay.rs)
//! with every judged edit measured against the session union AND the
//! session's instruction binding set, then judged by the core with
//! budget 0 (residue_replay_parts/round.rs). Run by hand:
//!
//!   CE_RESIDUE_TRANSCRIPTS=<dir> CE_RESIDUE_ROUND_OUT=<private file> \
//!     cargo test --release --test it -- --ignored residue_replay_round --nocapture
//!
//! The binding set is the shipped fold's (`instruct_live_prompts`,
//! `instruct_bind_shapes`), and again with a lifetime of 20 prompts and
//! of the whole session — counterfactuals of the instrument only. The
//! sessions walked and skipped are the sample leg's (CE_RESIDUE_LIMIT,
//! CE_RESIDUE_EXCLUDE, CE_RESIDUE_QUIET_MINUTES as there).
//! CE_RESIDUE_ROUND_OUT = a file outside the repository that receives
//!   one line per instructed site (and per erased or session site that
//!   also carries an instructed source): the lifetime, the record's stem,
//!   the edit's tool_use id and the row's integers — no text. Unset =
//!   no list.
//! Stdout carries integers with their denominators only.

use crate::residue_replay::{listed, transcripts, walk_list};
use crate::residue_replay_parts::round::{
    AGES, Counts, Instructed, LIFETIMES, Walk, flush, private_list,
};
use std::io::Write;

#[test]
#[ignore = "private-corpus instrument: run by hand, see the module header"]
fn residue_replay_round() {
    let Some(root) = transcripts("residue_replay_round") else {
        return;
    };
    let mut out = private_list("CE_RESIDUE_ROUND_OUT");
    let mut link = crate::tombstone_replay::tombstone_link();
    let (mut tally, list) = listed(&root);
    let mut c = Counts::default();
    walk_list(&list, &mut tally, |_, merged, _| {
        let sink = out.as_mut().map(|w| w as &mut dyn Write);
        let walk = Walk::new(&mut link, &mut c, sink);
        walk.drain(|| merged.next_event().map(|(_, e)| e));
    });
    flush(&mut out);
    println!(
        "sessions {} (excluded {}, live {}, unreadable records {}); judged edit events measured {}",
        list.len(),
        tally.excluded,
        tally.live,
        tally.unreadable,
        c.measured
    );
    let [sessions, with_edit, after] = c.bindable;
    println!(
        "sessions with a binding-shaped name {sessions}: with a judged edit {with_edit}; judged edits after the first such name {after}"
    );
    for (name, l) in LIFETIMES.iter().zip(&c.lifetimes) {
        println!("lifetime {name}:");
        println!(
            "  events with a non-empty binding set {} of {}",
            l.bound_events, c.measured
        );
        print_sites("  instructed sites", &l.sites);
        let ages: Vec<String> = AGES
            .iter()
            .zip(l.by_age)
            .map(|(a, n)| format!("{a}:{n}"))
            .collect();
        println!("  by age in prompts {}", ages.join(" "));
        println!(
            "  avoidBare {}; GENERIC-only names dropped: (event, name) pairs {}, distinct per session {}",
            l.avoid_bare, l.generic_pairs, l.generic_keys
        );
        println!(
            "  erased or session sites that also carry an instructed source {}; events with overInstructed at budget 0 {}",
            l.coincide, l.over_instructed
        );
    }
}

/// One `Instructed` tally on one line.
pub(crate) fn print_sites(label: &str, s: &Instructed) {
    let [remove, avoid, both] = s.by_source;
    let [bracketed, bare, prose] = s.by_kind;
    println!(
        "{label} {}: by source remove {remove}, avoid {avoid}, both {both}; by kind label-bracketed {bracketed}, label-bare {bare}, prose {prose}",
        s.total
    );
}
