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
//! keeps (residue_replay_parts/judge.rs). Prompts (what the user typed:
//! not a continuation summary (`isCompactSummary`), which is counted as
//! skipped) are collected and counted; no rule reads them before step 2.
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
//! The sample leg (`residue_replay_sample`, plan v2.36 step 1 second
//! half) walks the same stream and union and draws the residue sample
//! the labellers read (residue_replay_parts/sample.rs):
//!
//!   CE_RESIDUE_TRANSCRIPTS=<dir> CE_RESIDUE_SAMPLE=<out dir> \
//!     cargo test --release --test it -- --ignored residue_replay_sample --nocapture
//!
//! CE_RESIDUE_SAMPLE = a directory outside the repository; the leg
//!   writes two private files there, `events.jsonl` and
//!   `sessions.jsonl`, in two passes over one fixed session list (pass
//!   1 ranks and filters every event, the capped choice runs over that,
//!   pass 2 walks only the chosen sessions). Unset = a named skip. CE_RESIDUE_LIMIT applies
//!   as above; CE_RESIDUE_QUIET_MINUTES (default 60) skips a session a
//!   record of which was modified that recently.
//! CE_RESIDUE_EXCLUDE = comma-separated substrings of project folder
//!   names whose sessions both legs skip (residue_replay_parts/select.rs).
//!
//! The history leg is it/tombstone_replay.rs, unchanged: it replays a
//! git history (commit subjects are the public corpus's instructions
//! from step 2 on).

use crate::residue_replay_parts::judge::Session;
use crate::residue_replay_parts::merge::{self, Merged, records_in};
use crate::residue_replay_parts::sample::{self, Pass1};
use crate::residue_replay_parts::sample_write::Pass2;
use crate::residue_replay_parts::select::Select;
use crate::residue_replay_parts::strata::{CAP, K, choose};
use crate::residue_replay_parts::stream::Reader;
use crate::residue_replay_parts::tally::{Detail, Tally};
use sha2::{Digest, Sha256};
use std::collections::BTreeSet;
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
    let Some(root) = transcripts("residue_replay") else {
        return;
    };
    let mut link = crate::tombstone_replay::tombstone_link();
    let mut detail = Detail::open();
    let mut tally = Tally::default();
    let list = session_list(&root, &Select::from_env(false), &mut tally);
    walk_list(&list, &mut tally, |i, merged, tally| {
        let mut s = Session::new(i, &mut link, tally, &mut detail);
        while let Some((file, e)) = merged.next_event() {
            s.event(e, file > 0);
        }
        tally.sessions += 1;
        tally.unrun += merged.unrun();
    });
    tally.print();
}

/// The transcripts directory a leg reads, or None with the leg's
/// named skip printed.
pub(crate) fn transcripts(leg: &str) -> Option<std::ffi::OsString> {
    let root = std::env::var_os("CE_RESIDUE_TRANSCRIPTS");
    if root.is_none() {
        println!("{leg}: CE_RESIDUE_TRANSCRIPTS is unset; the leg is skipped");
    }
    root
}

/// The sessions a leg with the sample leg's filters walks, and the
/// tally that counted the skipped ones (session_list).
pub(crate) fn listed(root: &std::ffi::OsStr) -> (Tally, Vec<(usize, PathBuf)>) {
    let mut tally = Tally::default();
    let list = session_list(root, &Select::from_env(true), &mut tally);
    (tally, list)
}

/// The sessions a leg walks, fixed once: every session of the tree
/// (`CE_RESIDUE_LIMIT` of them, newest first) that `select` keeps, with
/// its ordinal — the position in the list BEFORE the filters, so the
/// legs agree on ordinals. The skipped ones are counted in `tally`.
pub(crate) fn session_list(
    root: &std::ffi::OsStr,
    select: &Select,
    tally: &mut Tally,
) -> Vec<(usize, PathBuf)> {
    let limit = std::env::var("CE_RESIDUE_LIMIT")
        .ok()
        .and_then(|s| s.parse().ok());
    let mut out = Vec::new();
    for (i, record) in sessions(Path::new(root), limit).into_iter().enumerate() {
        if select.excluded(&record) {
            tally.excluded += 1;
        } else if select.live(&record) {
            tally.live += 1;
        } else {
            out.push((i, record));
        }
    }
    out
}

/// Each listed session opened for the merge and handed to `walk` with
/// its ordinal; opening counts subagent records and unreadable ones.
pub(crate) fn walk_list(
    list: &[(usize, PathBuf)],
    tally: &mut Tally,
    mut walk: impl FnMut(usize, &mut Merged, &mut Tally),
) {
    for (i, record) in list {
        if let Some(mut merged) = open_session(record, tally) {
            walk(*i, &mut merged, tally);
        }
    }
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

#[test]
#[ignore = "private-corpus sampler: run by hand, see the module header"]
fn residue_replay_sample() {
    let (Some(out), Some(root)) = (
        std::env::var_os("CE_RESIDUE_SAMPLE"),
        std::env::var_os("CE_RESIDUE_TRANSCRIPTS"),
    ) else {
        println!(
            "residue_replay_sample: CE_RESIDUE_SAMPLE or CE_RESIDUE_TRANSCRIPTS is unset; the sample leg is skipped"
        );
        return;
    };
    let out = sample_dir(PathBuf::from(out));
    let (mut tally, list) = listed(&root);
    let mut pass1 = Pass1::default();
    walk_list(&list, &mut tally, |i, merged, _| pass1.session(i, merged));
    sample::print_population(&pass1, &tally);
    let choice = choose(&pass1.cands, &K, &CAP);
    let named: BTreeSet<usize> = choice.iter().flatten().map(|c| c.session).collect();
    let chosen: Vec<(usize, PathBuf)> = list
        .into_iter()
        .filter(|(i, _)| named.contains(i))
        .collect();
    let mut pass2 = Pass2::new(&out, &choice);
    // pass 2 re-opens the chosen sessions; its opening counts are not kept
    walk_list(&chosen, &mut Tally::default(), |i, merged, _| {
        pass2.session(i, merged)
    });
    let dropped = pass2.finish(&out);
    let shas = ["events.jsonl", "sessions.jsonl"].map(|f| sha256_hex(&out.join(f)));
    sample::print_sample(&choice, dropped, [&shas[0], &shas[1]]);
}

/// The hex SHA-256 of a written file.
pub(crate) fn sha256_hex(path: &Path) -> String {
    let bytes = std::fs::read(path).expect("the sample file was written");
    Sha256::digest(&bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// The sample directory, made, and never inside the repository tree.
fn sample_dir(out: PathBuf) -> PathBuf {
    std::fs::create_dir_all(&out).expect("the sample directory can be made");
    let repo = crate::common::repo_root()
        .canonicalize()
        .expect("the repository root");
    let inside = out
        .canonicalize()
        .expect("the sample directory")
        .starts_with(repo);
    assert!(
        !inside,
        "CE_RESIDUE_SAMPLE must lie outside the repository tree"
    );
    out
}
