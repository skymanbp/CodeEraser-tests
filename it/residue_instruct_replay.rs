//! The residue track's instruction leg (plan v2.36 step 2): the replay
//! instrument (it/residue_replay.rs) with the prompt hook's reading in
//! place of the tombstone rule. Run by hand:
//!
//!   CE_RESIDUE_TRANSCRIPTS=<dir> CE_RESIDUE_SAMPLE_EVENTS=<events.jsonl> \
//!     cargo test --release --test it -- --ignored residue_replay_instruct --nocapture
//!
//! Every real prompt (not a continuation summary) is read by
//! `tombstone::instruct::read` with no index; the session's live keys
//! follow the hook (names join, a revoking prompt's keys leave), and at
//! every edit event the age of the newest live instruction (in prompts)
//! and the live set's size are counted, split remove / avoid. The
//! sessions walked and skipped are the sample leg's (CE_RESIDUE_LIMIT,
//! CE_RESIDUE_EXCLUDE, CE_RESIDUE_QUIET_MINUTES as there).
//! CE_RESIDUE_SAMPLE_EVENTS = the frozen sample v1's private events file
//!   (its SHA-256 must be the one contracts/eval/residue-sample-v1.json
//!   records): only each line's `id` (the event's rank) is read, to
//!   count the sample's events at a moment with a live key. Unset = those
//!   counts are skipped by name.
//! Stdout carries integers with their denominators only.

use crate::residue_replay::{session_list, sha256_hex, walk_list};
use crate::residue_replay_parts::instruct::{BUCKETS, Counts, SPLITS, session};
use crate::residue_replay_parts::select::Select;
use crate::residue_replay_parts::tally::Tally;
use std::collections::BTreeSet;
use std::path::Path;

/// The frozen sample v1's event ranks, when its events file is named;
/// the file must be the one the record froze.
fn sample_ranks() -> Option<BTreeSet<u64>> {
    let path = std::env::var_os("CE_RESIDUE_SAMPLE_EVENTS")?;
    let path = Path::new(&path);
    let record = crate::common::repo_root().join("contracts/eval/residue-sample-v1.json");
    let doc: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(record).expect("the sample record"))
            .expect("the sample record parses");
    assert_eq!(
        doc["sha256"]["events"].as_str(),
        Some(sha256_hex(path).as_str()),
        "CE_RESIDUE_SAMPLE_EVENTS is not the frozen sample v1"
    );
    let text = std::fs::read_to_string(path).expect("the sample events");
    let ids = text.lines().map(|l| {
        let row: serde_json::Value = serde_json::from_str(l).expect("an event line");
        u64::from_str_radix(row["id"].as_str().expect("an id"), 16).expect("a hex rank")
    });
    Some(ids.collect())
}

#[test]
#[ignore = "private-corpus instrument: run by hand, see the module header"]
fn residue_replay_instruct() {
    let Some(root) = std::env::var_os("CE_RESIDUE_TRANSCRIPTS") else {
        println!("residue_replay_instruct: CE_RESIDUE_TRANSCRIPTS is unset; the leg is skipped");
        return;
    };
    let sample = sample_ranks();
    if sample.is_none() {
        println!(
            "residue_replay_instruct: CE_RESIDUE_SAMPLE_EVENTS is unset; sample counts skipped"
        );
    }
    let mut tally = Tally::default();
    let list = session_list(&root, &Select::from_env(true), &mut tally);
    let mut c = Counts::default();
    let ranks = sample.clone().unwrap_or_default();
    walk_list(&list, &mut tally, |_, merged, _| {
        session(merged, &ranks, &mut c)
    });
    println!(
        "sessions {} (excluded {}, live {}, unreadable records {}); sessions with a name {}",
        c.sessions[0], tally.excluded, tally.live, tally.unreadable, c.sessions[1]
    );
    print_prompts(&c);
    print_edits(&c, sample.map(|s| s.len()));
}

fn print_prompts(c: &Counts) {
    let [prompts, framed, frames, kept, refused, clipped] = c.prompts;
    println!(
        "prompts {}: with a frame {}, frames {}, kept sentences {}, refused candidates {}, clipped {}",
        prompts, framed, frames, kept, refused, clipped
    );
    let [remove, avoid] = c.by_kind;
    let [q, i, d, g] = c.by_shape;
    println!(
        "names by kind: remove {remove}, avoid {avoid}; by shape: quoted {q}, ident {i}, declared {d}, generic {g}"
    );
    let entries: Vec<String> = c
        .entries
        .iter()
        .map(|(e, [n, glued])| format!("{e} {n} (glued {glued})"))
        .collect();
    println!("frames per entry (of {frames}): {}", entries.join(", "));
    println!(
        "revoking prompts {} of {}; keys revoked any {}, remove {}, avoid {}; live at session end any {}, remove {}, avoid {}",
        c.revoking_prompts,
        prompts,
        c.revoked[0],
        c.revoked[1],
        c.revoked[2],
        c.live_at_end[0],
        c.live_at_end[1],
        c.live_at_end[2]
    );
}

fn print_edits(c: &Counts, sample: Option<usize>) {
    let row = |h: &[usize; 5]| {
        let cells: Vec<String> = BUCKETS
            .iter()
            .zip(h)
            .map(|(b, n)| format!("{b}:{n}"))
            .collect();
        format!("{} (of {})", cells.join(" "), h.iter().sum::<usize>())
    };
    for (i, split) in SPLITS.iter().enumerate() {
        println!(
            "edit events {}, live-set size [{split}]: {}",
            c.edits,
            row(&c.size_all[i])
        );
        println!(
            "  age of newest live [{split}] in prompts: {}",
            row(&c.age_all[i])
        );
        if sample.is_some() {
            println!("  sample events, age [{split}]: {}", row(&c.age_sample[i]));
        }
    }
    let [s, e, after] = c.avoid_sessions;
    println!(
        "sessions with an avoid name {s}: edit events {e}, after the first avoid name {after}"
    );
    if let Some(n) = sample {
        println!(
            "sample v1 events {n}: met in the walk {}, at a moment with a live key {}",
            c.sample_met, c.sample_live
        );
    }
}
