//! The instruction source of the tombstone class through the real hooks
//! (plan v2.36 step 3, brief §4): a prompt that asks to remove or avoid
//! a name, then a write that puts the name back as residue. A site only
//! the instruction made is recorded in the feed (`judged.instructed`,
//! `instructed_live`), speaks at `warn` at most whatever the tier — warn
//! at most until its own record clears the gate (step 7) — and lives for
//! the prompt that gave it and two prompts after it. Synthetic text only.

use crate::common;
use crate::tombstone_guard::sites;
use serde_json::Value;
use std::path::{Path, PathBuf};

const DENY: &str = "[guard]\nmode = \"observe\"\n\n[tombstone]\ntier = \"deny\"\nbudget = 0\n";
const OBSERVE: &str = "[guard]\nmode = \"observe\"\n\n[tombstone]\ntier = \"observe\"\n";

/// A fresh repository with `toml` as its ce.toml, one commit, nothing
/// erased.
fn repo(name: &str, toml: &str) -> PathBuf {
    let dir = common::tmp(name);
    let doc = format!("--- README.md\n# Intro\n\nHello.\n--- ce.toml\n{toml}");
    common::write_doc(&dir, &doc);
    common::init_and_commit(&dir, "seed");
    dir
}

fn prompt(dir: &Path, text: &str) {
    let out = common::run_hook(
        dir,
        &["prompt", "--hook"],
        &common::prompt_envelope(dir, text),
    );
    assert!(
        out.trim().is_empty(),
        "the prompt leg prints nothing: {out}"
    );
}

/// One Write of `after` at `rel` (its `before` seeded first): the hook's
/// stdout and the tombstone line it left, if any; the write lands.
fn write(dir: &Path, rel: &str, before: Option<&str>, after: &str) -> (String, Option<Value>) {
    let path = dir.join(rel);
    for text in before.into_iter().chain([after]) {
        let probe =
            (text == after).then(|| common::pretooluse_envelope_at(dir, rel, "Write", text));
        let out = probe.map(|env| common::run_hook(dir, &["probe", "--hook"], &env));
        std::fs::write(&path, text).expect("the side lands on disk");
        if let Some(out) = out {
            let last = common::observe_lines(dir)
                .pop()
                .filter(|l| l["event"] == "tombstone");
            return (out, last);
        }
    }
    unreachable!("the after side is always written")
}

const RESIDUE: &str = "# Notes\n\nretry_count is no longer needed.\n";

/// Where RESIDUE's sentence lands, spelled as the feed and the reason
/// spell a place (`file:line kind`), from its parts.
fn site() -> String {
    format!("{}:{} prose", "notes.md", 3)
}

/// A repository under `toml`, the prompt removing `retry_count`, and the
/// residue write: the repository, the hook's stdout and its tombstone line.
fn instructed(name: &str, toml: &str) -> (PathBuf, String, Value) {
    let dir = repo(name, toml);
    prompt(&dir, "remove `retry_count`");
    let (out, line) = write(&dir, "notes.md", None, RESIDUE);
    (dir, out, line.expect("a tombstone line"))
}

/// Stage `prose` as the notes' one paragraph.
fn staged(dir: &Path, prose: &str) {
    std::fs::write(dir.join("notes.md"), format!("# Notes\n\n{prose}\n")).expect("notes");
    common::git(dir, &["add", "-A"]);
}

/// a + c: the instructed residue is one instructed site, `over` false,
/// the binding set's size on the line, and observe says nothing.
#[test]
fn an_instructed_name_written_back_is_an_instructed_site() {
    let (_, out, line) = instructed("tomb-instruct-site", OBSERVE);
    assert!(out.trim().is_empty(), "observe stays silent: {out}");
    assert_eq!(line["judged"]["instructed"], 1, "{line}");
    assert_eq!(line["judged"]["over"], false, "{line}");
    assert_eq!(line["instructed_live"], 1, "{line}");
    assert_eq!(sites(&line).len(), 1, "{line}");
}

/// The residue write after `later` prompts that follow the instruction
/// (`later` = the prompts between: plain ones, or one that revokes).
fn after(tag: &str, later: &[&str]) -> Option<Value> {
    let dir = repo(tag, OBSERVE);
    prompt(&dir, "remove `retry_count`");
    for text in later {
        prompt(&dir, text);
    }
    write(&dir, "notes.md", None, RESIDUE).1
}

/// b: both sides of the lifetime boundary — after TWO further prompts
/// the write still binds; after THREE it binds nothing, and with nothing
/// erased and nothing bound the leg leaves no line at all.
#[test]
fn the_instruction_binds_two_further_prompts_and_not_three() {
    let two = after("tomb-instruct-life-2", &["hello there"; 2]).expect("a tombstone line");
    let bound = (&two["instructed_live"], &two["judged"]["instructed"]);
    assert_eq!(bound, (&Value::from(1), &Value::from(1)), "{two}");
    let three = after("tomb-instruct-life-3", &["hello there"; 3]);
    assert!(three.is_none(), "{three:?}");
}

/// The way out the instructed sentence names: a later prompt that
/// mentions the name plainly revokes the instruction, and the residue
/// write then binds nothing.
#[test]
fn a_plain_mention_in_a_later_prompt_revokes_the_instruction() {
    let line = after("tomb-instruct-revoked", &["keep retry_count as it was"]);
    assert!(line.is_none(), "{line:?}");
}

/// d: under tier deny and budget 0 the instructed-only site WARNS and
/// the write goes through; an erased site in the same session denies.
#[test]
fn the_instructed_site_warns_at_most_while_an_erased_site_still_denies() {
    let (dir, out, line) = instructed("tomb-instruct-deny", DENY);
    let said: Value = serde_json::from_str(out.trim()).expect("a decision");
    let decision = &said["hookSpecificOutput"]["permissionDecision"];
    assert_eq!(decision, "allow", "warn, never above: {out}");
    let reason = said["hookSpecificOutput"]["permissionDecisionReason"].to_string();
    assert!(reason.contains(&site()), "{reason}");
    assert_eq!(
        (&line["applied"], &line["judged"]["over"]),
        (&Value::Bool(true), &Value::Bool(false))
    );
    let before = "# Menu\n\n## dongpo\n";
    let (out, line) = write(
        &dir,
        "menu.md",
        Some(before),
        "# Menu\n\n## Sides (no dongpo)\n",
    );
    let said: Value = serde_json::from_str(out.trim()).expect("a decision");
    assert_eq!(
        said["hookSpecificOutput"]["permissionDecision"], "deny",
        "{out}"
    );
    assert_eq!(line.expect("a tombstone line")["judged"]["over"], true);
}

/// e: an avoided name mentioned bare is counted, never a site, and said
/// nothing; the same name in a negated sentence is an instructed site.
#[test]
fn an_avoided_bare_mention_is_counted_and_a_negated_one_is_a_site() {
    let dir = repo("tomb-instruct-avoid", OBSERVE);
    prompt(&dir, "don't mention `retry_count`");
    let (out, line) = write(
        &dir,
        "notes.md",
        None,
        "# Notes\n\nWe call retry_count here.\n",
    );
    let line = line.expect("a tombstone line");
    assert!(out.trim().is_empty(), "{out}");
    assert_eq!(line["judged"]["avoid_bare"], 1, "{line}");
    assert!(sites(&line).is_empty(), "{line}");
    let (_, line) = write(
        &dir,
        "notes.md",
        None,
        "# Notes\n\nretry_count is not used.\n",
    );
    let line = line.expect("a tombstone line");
    assert_eq!(line["judged"]["instructed"], 1, "{line}");
}

/// f: a name admitted only by the generic floors (no index: the shape
/// is GENERIC alone) is live in the feed and binds nothing.
#[test]
fn a_generic_only_name_binds_nothing() {
    let dir = repo("tomb-instruct-generic", OBSERVE);
    prompt(&dir, "删除东坡肉炖菜");
    let instruct = common::observe_lines(&dir)
        .into_iter()
        .rfind(|l| l["event"] == "instruct")
        .expect("an instruct line");
    assert_eq!(instruct["index"], "none", "{instruct}");
    assert_eq!(instruct["wide"][0][3], 8, "GENERIC alone: {instruct}");
    let (_, line) = write(
        &dir,
        "notes.md",
        None,
        "# Notes\n\n东坡肉炖菜不再需要了。\n",
    );
    assert!(line.is_none(), "{line:?}");
}

/// `ce commitmsg` over the staged set: (exit code, stdout + stderr).
fn commitmsg(dir: &Path, msg: &str) -> (Option<i32>, String) {
    std::fs::write(dir.join(".git/COMMIT_EDITMSG"), msg).expect("message");
    let out = common::run_ce(dir, &["commitmsg", ".git/COMMIT_EDITMSG"]);
    let text =
        String::from_utf8_lossy(&out.stdout).into_owned() + &String::from_utf8_lossy(&out.stderr);
    (out.status.code(), text)
}

/// g: the subject line instructs this run; staged prose writing the name
/// back is a warning line and exit 0; an erased name with a mark still
/// refuses the commit (exit 1).
#[test]
fn commitmsg_warns_on_its_subject_and_refuses_on_an_erased_site() {
    let dir = repo("tomb-instruct-commitmsg", DENY);
    staged(&dir, "retry_count is no longer used.");
    let (code, text) = commitmsg(&dir, "Remove retry_count\n");
    assert_eq!(code, Some(0), "{text}");
    assert!(
        text.contains("a warning, not enforced") && text.contains(&site()),
        "{text}"
    );
    let line = common::last_observe(&dir);
    assert_eq!(line["tombstone"]["judged"]["instructed"], 1, "{line}");
    let dir = crate::tombstone_audit::erased("tomb-instruct-commitmsg-erased");
    common::declare(&dir, DENY);
    staged(&dir, "braise_pork is no longer needed.");
    let (code, text) = commitmsg(&dir, "Tidy the notes\n");
    assert_eq!(code, Some(1), "{text}");
}

/// h: the Stop audit binds the session's live instruction, carries the
/// keys on its line and does not block on an instructed site alone — it
/// says the instructed warning to the user (plan v2.36 step 7).
#[test]
fn the_stop_audit_records_an_instructed_site_and_does_not_block() {
    let dir = repo("tomb-instruct-stop", DENY);
    prompt(&dir, "remove `retry_count`");
    std::fs::write(dir.join("notes.md"), RESIDUE).expect("notes");
    let voice = common::stop_voice(&dir).expect("the instructed warning is said");
    let said = voice["systemMessage"].as_str().expect("a line");
    assert!(
        said.contains("write back a name the instruction asks to remove"),
        "{said}"
    );
    let line = common::stop_observe(&dir);
    let t = &line["tombstone"];
    assert_eq!(
        (&t["judged"]["instructed"], &t["instructed_live"]),
        (&Value::from(1), &Value::from(1)),
        "{line}"
    );
    assert_eq!(t["judged"]["over"], false, "{line}");
}

/// A commit message is never a site of its own instruction: the subject
/// `Remove retry_count` binds the staged pairs' surfaces only, so a body
/// saying the name is gone is no instructed site and no warning.
#[test]
fn the_message_is_no_site_of_its_own_subject() {
    let dir = repo("tomb-instruct-commitmsg-self", DENY);
    std::fs::write(dir.join("README.md"), "# Intro\n\nHello again.\n").expect("readme");
    common::git(&dir, &["add", "-A"]);
    let (code, text) = commitmsg(
        &dir,
        "Remove retry_count\n\nretry_count is no longer used.\n",
    );
    assert_eq!(code, Some(0), "{text}");
    assert!(!text.contains("a warning, not enforced"), "{text}");
    let line = common::last_observe(&dir);
    assert!(
        line["tombstone"]["judged"].get("instructed").is_none(),
        "{line}"
    );
}
