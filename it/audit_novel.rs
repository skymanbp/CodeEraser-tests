//! The Stop audit's novelty count, end to end (plan v2.36 step 7): of
//! the duplicate blocks the audit convicted, the feed says how many
//! the change brought (`novel_blocks`) — a clone the session wrote is
//! novel, a clone that stood at HEAD between two files the session
//! merely touched is not, and a line with no duplicate carries neither
//! key. The block decision is not this battery's: observe mode only.

use crate::common::{
    commit_all, git, last_observe, rust_near_miss, seed_git_clone_repo as seed_repo,
    stop_observe as observed, stop_voice, tmp,
};

/// A short function sharing no 50-token run with the seed's clones.
const LONE: &str = "\nfn lone() -> i64 {\n    41\n}\n";

fn counts(line: &serde_json::Value) -> (u64, Option<u64>) {
    assert_eq!(line["degraded"], false, "measured: {line}");
    let dups = line["dup_blocks"].as_u64().expect("dup_blocks");
    (dups, line["novel_blocks"].as_u64())
}

#[test]
fn a_clone_the_change_wrote_is_novel() {
    let dir = tmp("audit-novel-new");
    seed_repo(&dir, "observe");
    let (dups, novel) = counts(&observed(&dir));
    assert!(dups >= 1, "the staged clone convicts");
    assert_eq!(novel, Some(dups), "every convicted block is the change's");
}

#[test]
fn a_clone_that_stood_at_head_is_not_novel() {
    let dir = tmp("audit-novel-old");
    seed_repo(&dir, "observe");
    git(&dir, &["commit", "-qm", "clone at HEAD"]);
    let b = dir.join("b.rs");
    let text = std::fs::read_to_string(&b).expect("b.rs");
    std::fs::write(&b, text + LONE).expect("touch b.rs elsewhere");
    let (dups, novel) = counts(&observed(&dir));
    assert!(dups >= 1, "a touched side convicts as before");
    assert_eq!(novel, Some(0), "nothing the change brought");
}

#[test]
fn a_line_without_duplicates_carries_neither_key() {
    let dir = tmp("audit-novel-none");
    seed_repo(&dir, "observe");
    commit_all(&dir, "clone at HEAD");
    std::fs::write(dir.join("c.rs"), LONE).expect("c.rs");
    let line = observed(&dir);
    assert_eq!(counts(&line), (0, None));
    assert!(line.get("novel_unread").is_none(), "{line}");
}

/// The summary says the newly introduced count under its own name
/// (`dupState` 0): a pre-existing clone (a.rs / b.rs) and a new copy of
/// another shape (c.rs's) in the same changed file convict together,
/// the summary counts only the copy.
#[test]
fn the_summary_names_the_newly_introduced_blocks() {
    let dir = tmp("audit-novel-summary");
    seed_repo(&dir, "observe");
    std::fs::write(dir.join("c.rs"), rust_near_miss(0)).expect("c.rs");
    commit_all(&dir, "clone at HEAD, another shape beside it");
    let b = dir.join("b.rs");
    let text = std::fs::read_to_string(&b).expect("b.rs");
    std::fs::write(&b, text + "\n" + &rust_near_miss(0)).expect("a new copy in b.rs");
    let voice = stop_voice(&dir).expect("the summary speaks");
    let (dups, novel) = counts(&last_observe(&dir));
    let novel = novel.expect("measured");
    assert!(dups > novel && novel >= 1, "{dups} convicted, {novel} new");
    let said = voice["systemMessage"].as_str().expect("a line");
    let named = format!("{novel} duplicate block(s) the change brought against HEAD");
    assert!(said.contains(&named), "{said}");
}
