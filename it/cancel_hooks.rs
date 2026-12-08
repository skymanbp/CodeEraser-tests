//! The cancel class through the real hooks (plan v2.36 step 5): off
//! unless `[cancel] tier` is declared — no line, no sentence — and once
//! declared, the PreToolUse leg, `ce precommit` and the Stop audit judge
//! the same commented-out body over cancel/1 and speak at the class's
//! tier past its budget, each naming the site.

use crate::common;
use crate::tombstone_guard::site;
use std::path::{Path, PathBuf};

/// A body with two statements before its return.
const BEFORE: &str = "def f(a, b):\n    t = a + b\n    u = t * 2\n    return u\n";
/// The same body with both statements commented out.
const AFTER: &str = "def f(a, b):\n    # t = a + b\n    # u = t * 2\n    return a\n";

/// A committed repo holding BEFORE at a.py under `toml`.
fn seeded(name: &str, toml: &str) -> PathBuf {
    let dir = common::tmp(name);
    common::write_doc(&dir, &format!("--- a.py\n{BEFORE}--- ce.toml\n{toml}"));
    common::init_and_commit(&dir, "seed");
    dir
}

const OBSERVE: &str = "[guard]\nmode = \"observe\"\n";

fn armed(tier: &str) -> String {
    format!("{OBSERVE}\n[cancel]\ntier = \"{tier}\"\nbudget = 0\n")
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
    std::fs::write(dir.join("a.py"), AFTER).expect("the edit lands");
    common::git(dir, &["add", "-A"]);
    let out = common::run_ce(dir, &["precommit"]);
    let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
    (out.status.success(), stdout, common::last_observe(dir))
}

#[test]
fn an_undeclared_class_writes_no_line_and_says_nothing() {
    let dir = seeded("cancel-off", OBSERVE);
    let env = common::pretooluse_envelope_at(&dir, "a.py", "Write", AFTER);
    let out = common::run_hook(&dir, &["probe", "--hook"], &env);
    assert!(out.trim().is_empty(), "{out}");
    assert!(last_of(&dir, "cancel").is_none(), "no cancel line");
    let (ok, stdout, line) = precommit(&dir);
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
