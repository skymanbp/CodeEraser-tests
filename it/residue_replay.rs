//! The residue track's replay instrument (plan v2.36 step 1; design
//! docs/reference/residue-track.md §7). A standing ignored leg, run by
//! hand:
//!
//!   cargo test --release --test it -- --ignored residue_replay --nocapture
//!
//! The transcripts leg reads local Claude Code session records — the
//! real prompt → Edit / Write stream, subagents' edits included — and
//! runs the SHIPPED tombstone
//! rule over every edit, with the session union the PreToolUse leg
//! keeps (residue_replay_parts/judge.rs). Prompts are collected and
//! counted; no rule reads them before step 2.
//!
//! CE_RESIDUE_TRANSCRIPTS = a directory of per-project folders; each
//!   top-level `*.jsonl` of a folder (or of the directory itself) is
//!   one session, together with every subagent record under its sibling
//!   `<stem>/subagents/` — merged into one stream by row timestamp
//!   (residue_replay_parts/merge.rs, streaming). Unset = a named skip.
//! CE_RESIDUE_LIMIT = how many sessions (top-level records), newest
//!   first (default: all).
//! CE_RESIDUE_OUT = where per-site detail goes (default: nowhere).
//!
//! The records are private: stdout carries aggregate integers only —
//! no path, name or sentence of a record ever reaches it, a test name,
//! a tracked file or a commit message. Per-site detail goes only to the
//! file CE_RESIDUE_OUT names.
//!
//! The history leg is it/tombstone_replay.rs, unchanged: it replays a
//! git history (commit subjects are the public corpus's instructions
//! from step 2 on).

use crate::residue_replay_parts::judge::Session;
use crate::residue_replay_parts::merge::{self, Merged, records_in};
use crate::residue_replay_parts::stream::Reader;
use crate::residue_replay_parts::tally::{Detail, Tally};
use codeeraser::tombstone::wire;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

/// Every session record of the tree, newest first, at most `limit`.
fn sessions(root: &Path, limit: Option<usize>) -> Vec<PathBuf> {
    let folders = std::fs::read_dir(root)
        .into_iter()
        .flatten()
        .filter_map(Result::ok);
    let mut all: Vec<(SystemTime, PathBuf)> = records_in(root)
        .into_iter()
        .chain(
            folders
                .map(|e| e.path())
                .filter(|p| p.is_dir())
                .flat_map(|d| records_in(&d)),
        )
        .map(|p| {
            (
                std::fs::metadata(&p)
                    .and_then(|m| m.modified())
                    .unwrap_or(SystemTime::UNIX_EPOCH),
                p,
            )
        })
        .collect();
    all.sort_by(|a, b| b.0.cmp(&a.0));
    all.into_iter()
        .map(|(_, p)| p)
        .take(limit.unwrap_or(usize::MAX))
        .collect()
}

#[test]
#[ignore = "private-corpus instrument: run by hand, see the module header"]
fn residue_replay_transcripts() {
    let Some(root) = std::env::var_os("CE_RESIDUE_TRANSCRIPTS") else {
        println!("residue_replay: CE_RESIDUE_TRANSCRIPTS is unset; the transcripts leg is skipped");
        return;
    };
    let limit = std::env::var("CE_RESIDUE_LIMIT")
        .ok()
        .and_then(|s| s.parse().ok());
    let mut link = codeeraser::corelink::judged::open(&crate::common::core_bin(), wire::CAP)
        .expect("a core offering tombstone/1");
    let (mut tally, mut detail) = (Tally::default(), Detail::open());
    for (i, record) in sessions(Path::new(&root), limit).iter().enumerate() {
        let Some(mut merged) = open_session(record, &mut tally) else {
            continue;
        };
        let mut s = Session::new(i, &mut link, &mut tally, &mut detail);
        while let Some((file, e)) = merged.next_event() {
            s.event(e, file > 0);
        }
        tally.sessions += 1;
        tally.unrun += merged.unrun();
    }
    tally.print();
}

/// A session's records opened for the merge — the top-level record
/// first, then its subagent records — or None when the top-level
/// record cannot be opened. Every record that cannot be opened is
/// counted unreadable.
fn open_session(record: &Path, tally: &mut Tally) -> Option<Merged> {
    let Some(main) = Reader::open(record) else {
        tally.unreadable += 1;
        return None;
    };
    let mut readers = vec![main];
    for sub in merge::subagent_records(record) {
        match Reader::open(&sub) {
            Some(r) => readers.push(r),
            None => tally.unreadable += 1,
        }
    }
    tally.subagent_records += readers.len() - 1;
    Some(Merged::new(readers))
}
