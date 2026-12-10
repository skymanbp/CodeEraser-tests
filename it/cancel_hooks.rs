//! The cancel class through the real hooks (plan v2.36 step 5): off
//! unless `[cancel] tier` is declared — no line, no sentence — and once
//! declared, the PreToolUse leg, `ce precommit` and the Stop audit judge
//! the same commented-out body over cancel/1 and speak at the class's
//! tier past its budget, each naming the site. Plan v2.36 step 6: a
//! store a later write overrides (kind 2, way (d)) is read off the flow
//! judgment the hook's flow leg made, in the PreToolUse leg and in the
//! git-hook and Stop legs alike; a sum taken back (kind 3) is counted.

use crate::common;
use crate::tombstone_guard::site;
use std::path::{Path, PathBuf};

/// A body with two statements before its return.
const BEFORE: &str = "def f(a, b):\n    t = a + b\n    u = t * 2\n    return u\n";
/// The same body with both statements commented out.
const AFTER: &str = "def f(a, b):\n    # t = a + b\n    # u = t * 2\n    return a\n";

/// A committed repo holding BEFORE at a.py under `toml`.
fn seeded(name: &str, toml: &str) -> PathBuf {
    seeded_with(name, toml, BEFORE)
}

/// A committed repo holding `before` at a.py under `toml`.
fn seeded_with(name: &str, toml: &str, before: &str) -> PathBuf {
    let dir = common::tmp(name);
    common::write_doc(&dir, &format!("--- a.py\n{before}--- ce.toml\n{toml}"));
    common::init_and_commit(&dir, "seed");
    dir
}

const OBSERVE: &str = "[guard]\nmode = \"observe\"\n[tombstone]\ntier = \"observe\"\n";

fn armed(tier: &str) -> String {
    format!("{OBSERVE}\n[cancel]\ntier = \"{tier}\"\nbudget = 0\n")
}

/// The guard's reason for refusing `after` written at a.py.
fn refused(dir: &Path, after: &str) -> String {
    let env = common::pretooluse_envelope_at(dir, "a.py", "Write", after);
    common::expect_decision(dir, &env, "deny")
}

/// The last line of `event` in the feed, if any.
fn last_of(dir: &Path, event: &str) -> Option<serde_json::Value> {
    let log = std::fs::read_to_string(dir.join(".ce/observe.ndjson")).ok()?;
    log.lines()
        .rev()
        .filter_map(|l| serde_json::from_str::<serde_json::Value>(l).ok())
        .find(|l| l["event"] == event)
}

/// AFTER staged and `ce precommit` run: whether it let the commit
/// through, what it printed, and its feed line.
fn precommit(dir: &Path) -> (bool, String, serde_json::Value) {
    precommit_with(dir, AFTER)
}

/// `after` staged at a.py and `ce precommit` run.
fn precommit_with(dir: &Path, after: &str) -> (bool, String, serde_json::Value) {
    std::fs::write(dir.join("a.py"), after).expect("the edit lands");
    common::git(dir, &["add", "-A"]);
    let out = common::run_ce(dir, &["precommit"]);
    let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
    (out.status.success(), stdout, common::last_observe(dir))
}

/// Plan v2.36 step 7: undeclared, the core's factory table judges —
/// `commented` at deny, budget 0, so the commented-out run is refused
/// and the line names the kinds that are on; `[cancel] tier = "off"`,
/// the way back, writes no line and says nothing.
#[test]
fn an_undeclared_class_judges_at_the_factory_table_and_off_says_nothing() {
    let dir = seeded("cancel-factory", OBSERVE);
    let reason = refused(&dir, AFTER);
    assert!(reason.contains("commented-out run(s) of code"), "{reason}");
    let line = last_of(&dir, "cancel").expect("a cancel line");
    let tiers = serde_json::json!({"commented": "deny", "overridden": "deny"});
    assert_eq!(
        (&line["tiers"], &line["mode"]),
        (&tiers, &serde_json::json!("deny")),
        "{line}"
    );
    let off = seeded(
        "cancel-off",
        &format!("{OBSERVE}\n[cancel]\ntier = \"off\"\n"),
    );
    let env = common::pretooluse_envelope_at(&off, "a.py", "Write", AFTER);
    let out = common::run_hook(&off, &["probe", "--hook"], &env);
    assert!(out.trim().is_empty(), "{out}");
    assert!(last_of(&off, "cancel").is_none(), "no cancel line");
    let (ok, stdout, line) = precommit(&off);
    assert!(ok && line.get("cancel").is_none(), "{stdout} {line}");
}

#[test]
fn a_deny_tier_past_its_budget_refuses_the_write_naming_the_site() {
    let dir = seeded("cancel-guard-deny", &armed("deny"));
    let env = common::pretooluse_envelope_at(&dir, "a.py", "Write", AFTER);
    let reason = common::expect_decision(&dir, &env, "deny");
    assert!(
        reason.contains("[cancel] budget") && reason.contains("a.py:2"),
        "{reason}"
    );
    let line = last_of(&dir, "cancel").expect("a cancel line");
    let judged = &line["judged"];
    assert_eq!(
        judged["sites"],
        serde_json::json!([site("a.py", 2, "commented")])
    );
    let read = [&line["mode"], &judged["over"], &line["applied"]];
    assert_eq!(
        read,
        [
            &serde_json::json!("deny"),
            &serde_json::json!(true),
            &serde_json::json!(false)
        ]
    );
}

/// Deny refuses the commit naming the site, and the Stop blocks on the
/// same judgment; observe records the site and lets the commit through.
#[test]
fn the_git_hook_faces_and_the_stop_judge_at_the_declared_tier() {
    let dir = seeded("cancel-audit-deny", &armed("deny"));
    let (ok, stdout, line) = precommit(&dir);
    assert!(
        !ok && stdout.contains("[cancel] budget") && stdout.contains("a.py:2"),
        "{stdout}"
    );
    assert_eq!(line["cancel"]["judged"]["over"], true, "{line}");
    common::assert_stop_blocks(&dir, "[cancel] budget");
    let dir = seeded("cancel-audit-observe", &armed("observe"));
    let (ok, stdout, line) = precommit(&dir);
    assert!(ok && stdout.contains("1 cancel site(s)"), "{stdout}");
    assert_eq!(line["cancel"]["judged"]["commented"], 1, "{line}");
}

/// A kept write that a write added before its read now overrides.
const STORED: &str = "def f(a, b):\n    t = a + b\n    return t\n";
const OVERRIDDEN: &str = "def f(a, b):\n    t = a + b\n    t = 0\n    return t\n";

/// Plan v2.36 step 7: a kind turned on alone is still measured — the
/// whole class off with `overridden` back at deny, and the factory table
/// with `commented` off, both refuse the overridden store.
#[test]
fn one_kind_on_alone_still_refuses_its_site() {
    for (tag, cancel) in [
        (
            "cancel-one-kind",
            "[cancel]\ntier = \"off\"\n[cancel.kinds]\noverridden = \"deny\"\n",
        ),
        (
            "cancel-no-commented",
            "[cancel.kinds]\ncommented = \"off\"\n",
        ),
    ] {
        let dir = seeded_with(tag, &format!("{OBSERVE}\n{cancel}"), STORED);
        let reason = refused(&dir, OVERRIDDEN);
        assert!(
            reason.contains("overrides before anything reads them"),
            "{tag}: {reason}"
        );
    }
}

/// Kind 2 way (d) reads the flow judgment the flow leg asked: the write
/// is refused with the kind's own sentence, and the commit and the Stop
/// read the same site off the audit's flow judgment.
#[test]
fn an_overridden_store_is_read_off_the_flow_legs_judgment() {
    let dir = seeded_with("cancel-guard-overridden", &armed("deny"), STORED);
    let env = common::pretooluse_envelope_at(&dir, "a.py", "Write", OVERRIDDEN);
    let reason = common::expect_decision(&dir, &env, "deny");
    assert!(
        reason.contains("Delete the first write or definition instead of overriding it"),
        "{reason}"
    );
    let line = last_of(&dir, "cancel").expect("a cancel line");
    assert_eq!(line["judged"]["overridden"], 1, "{line}");
    assert!(line.get("flow_unread").is_none(), "{line}");
    let (ok, stdout, line) = precommit_with(&dir, OVERRIDDEN);
    assert!(
        !ok && stdout.contains("1 overridden") && stdout.contains("delete the first write"),
        "{stdout}"
    );
    assert_eq!(line["cancel"]["judged"]["overridden"], 1, "{line}");
    common::assert_stop_blocks(&dir, "overrides before anything reads them");
}

/// A term subtracted and added back among others: kind 3 at observe is
/// recorded and counted, the commit let through.
#[test]
fn a_sum_taken_back_is_counted_at_observe() {
    let before = "def f(base, pad):\n    x = base\n    return x\n";
    let after = "def f(base, pad):\n    x = base - pad + pad\n    return x\n";
    let dir = seeded_with("cancel-audit-inverse", &armed("observe"), before);
    let (ok, stdout, line) = precommit_with(&dir, after);
    assert!(ok && stdout.contains("1 inverse"), "{stdout}");
    assert_eq!(line["cancel"]["judged"]["inverse"], 1, "{line}");
}

/// A batch holding a new file with a unit (its before side has none)
/// beside an edited file with an overridden store: the before sides go
/// in one request, and the new file's empty side takes nothing away from
/// the other pair — the site is judged and no pair is unread.
#[test]
fn a_new_file_beside_an_overridden_store_leaves_the_store_judged() {
    let dir = seeded_with("cancel-audit-newfile", &armed("deny"), STORED);
    let fresh = "def g(x):\n    y = x * 2\n    return y\n";
    std::fs::write(dir.join("b.py"), fresh).expect("the new file lands");
    let (ok, stdout, line) = precommit_with(&dir, OVERRIDDEN);
    let cancel = &line["cancel"];
    assert!(!ok && stdout.contains("1 overridden"), "{stdout}");
    assert_eq!(cancel["judged"]["overridden"], 1, "{line}");
    assert!(cancel.get("flow_unread").is_none(), "{line}");
    common::assert_stop_blocks(&dir, "overrides before anything reads them");
    let stop = common::last_observe(&dir);
    assert!(stop["cancel"].get("flow_unread").is_none(), "{stop}");
}

/// Both classes at warn, the flow class's tier declared beside the
/// cancel table (`with_cancel` false: the flow tier alone).
fn both_warn(with_cancel: bool) -> String {
    let cancel = if with_cancel {
        "\n[cancel]\ntier = \"warn\"\nbudget = 0\n"
    } else {
        "\n[cancel]\ntier = \"off\"\n"
    };
    format!("{OBSERVE}\n[flow]\ntier = \"warn\"\n{cancel}")
}

/// An unrelated novel flow finding: a new function with a statement
/// after its return.
const UNRELATED: &str = "\ndef g(x):\n    return x\n    x = 2\n";

/// The write's reason under `toml`, and the flow line it left.
fn reason_and_flow(name: &str, toml: &str, after: &str) -> (String, serde_json::Value) {
    let dir = seeded_with(name, toml, STORED);
    let env = common::pretooluse_envelope_at(&dir, "a.py", "Write", after);
    let reason = common::expect_decision(&dir, &env, "allow");
    (reason, last_of(&dir, "flow").expect("a flow line"))
}

/// Plan v2.36 step 6: a store the cancel class speaks for (kind 2) is
/// said once, by the cancel class; the flow line still records it.
#[test]
fn a_line_both_classes_judge_is_said_once_by_the_cancel_class() {
    let (reason, flow) = reason_and_flow("cancel-flow-once", &both_warn(true), OVERRIDDEN);
    assert!(
        reason.contains("overrides before anything reads them"),
        "{reason}"
    );
    assert!(!reason.contains("dead-code finding"), "{reason}");
    assert_eq!(flow["flow"]["novel"], 1, "{flow}");
}

/// The flow sentence keeps a novel finding on another line, and says
/// it alone; with no cancel table the flow sentence is as before.
#[test]
fn the_flow_sentence_keeps_what_the_cancel_class_does_not_say() {
    let after = format!("{OVERRIDDEN}{UNRELATED}");
    let (reason, flow) = reason_and_flow("cancel-flow-other", &both_warn(true), &after);
    assert!(
        reason.contains("overrides before anything reads them"),
        "{reason}"
    );
    assert!(
        reason.contains("1 new dead-code finding") && reason.contains("(first: g "),
        "{reason}"
    );
    assert_eq!(flow["flow"]["novel"], 2, "{flow}");
    let (alone, _) = reason_and_flow("cancel-flow-alone", &both_warn(false), OVERRIDDEN);
    assert!(
        alone.contains("1 new dead-code finding") && alone.contains("(first: f "),
        "{alone}"
    );
}
