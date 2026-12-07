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

use crate::residue_replay::walk_list;
use crate::residue_replay_parts::round::{AGES, Counts, Instructed, LIFETIMES, Walk};
use crate::residue_replay_parts::run::{Run, private};

#[test]
#[ignore = "private-corpus instrument: run by hand, see the module header"]
fn residue_replay_round() {
    let Some(mut p) = private("residue_replay_round", "CE_RESIDUE_ROUND_OUT") else {
        return;
    };
    let mut c = Counts::default();
    walk_list(&p.list, &mut p.tally, |_, merged, _| {
        let walk = Walk::new(&mut p.run.link, &mut c, Run::sink(&mut p.run.out));
        walk.drain(|| merged.next_event().map(|(_, e)| e));
    });
    p.run.finish();
    let t = &p.tally;
    println!(
        "sessions {} (excluded {}, live {}, unreadable records {}); judged edit events measured {}",
        p.list.len(),
        t.excluded,
        t.live,
        t.unreadable,
        c.measured
    );
    let [sessions, with_edit, after] = c.bindable;
    println!(
        "sessions with a binding-shaped name {sessions}: with a judged edit {with_edit}; judged edits after the first such name {after}"
    );
    print_lifetimes(&c);
}

/// The round's counters, lifetime by lifetime.
pub(crate) fn print_lifetimes(c: &Counts) {
    for (name, l) in LIFETIMES.iter().zip(&c.lifetimes) {
        println!("lifetime {name}:");
        println!(
            "  events with a non-empty binding set {} of {}",
            l.bound_events, c.measured
        );
        print_sites("  instructed sites", &l.sites);
        println!("  by age in prompts {}", named(&AGES, &l.by_age, ":", " "));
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

/// Names and their counts on one line: `name<sep>count`, joined.
pub(crate) fn named(names: &[&str], counts: &[usize], sep: &str, join: &str) -> String {
    let cells: Vec<String> = names
        .iter()
        .zip(counts)
        .map(|(a, n)| format!("{a}{sep}{n}"))
        .collect();
    cells.join(join)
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
