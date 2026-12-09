//! The write's target read once (plan v2.36 step 7): the hook reads the
//! envelope's path against its `cwd` and spells a path that differs
//! from the root's spelling (`..`, letter case) under the root as the
//! root spells it (`root::target`, called once in `guard::write_event`).
//! Every case runs a write twice, once spelled as the root spells it
//! and once spelled differently, and the two runs must print the same
//! decision and leave the same feed lines, the `file` field included.
//! Each run is its own session unless the case is about the session.

use crate::common;
use serde_json::Value;
use std::path::{Path, PathBuf};

mod forms;

/// What one hook run printed and the feed lines it appended under
/// `feed`, the clock, the session and the call id blanked.
fn hooked(feed: &Path, args: &[&str], dir: &Path, envelope: &str) -> (String, Vec<Value>) {
    let before = common::observe_lines(feed).len();
    let out = common::run_hook(dir, args, envelope);
    let lines = common::observe_lines(feed).into_iter().skip(before);
    let blank = |mut v: Value| {
        for key in ["ts_ms", "elapsed_ms", "session_id", "tool_use_id"] {
            if v.get(key).is_some() {
                v[key] = Value::Null;
            }
        }
        v
    };
    (out.trim().to_string(), lines.map(blank).collect())
}

/// `envelope` with its target spelled `path` and its session `session`.
fn respelled(envelope: &str, path: &str, session: &str) -> String {
    let mut v: Value = serde_json::from_str(envelope).expect("envelope");
    v["tool_input"]["file_path"] = Value::from(path);
    v["session_id"] = Value::from(session);
    v.to_string()
}

/// A PreToolUse Write of `content` to `rel` under `dir`, run once per
/// spelling of `forms::spellings` (each its own session), every run
/// answered alike; the first run's decision and lines.
fn alike(feed: &Path, dir: &Path, rel: &str, content: &str, case: bool) -> (String, Vec<Value>) {
    let env = common::pretooluse_envelope_at(dir, rel, "Write", content);
    let runs: Vec<(String, Vec<Value>)> = forms::spellings(dir, rel, case)
        .iter()
        .enumerate()
        .map(|(i, path)| {
            let respelled = respelled(&env, path, &format!("s{i}"));
            hooked(feed, &["probe", "--hook"], dir, &respelled)
        })
        .collect();
    for (i, run) in runs.iter().enumerate().skip(1) {
        assert_eq!(run, &runs[0], "spelling {i} of {rel} answered differently");
    }
    runs.into_iter().next().expect("a run")
}

/// The decision's reason, or "" when the hook said nothing.
fn reason(out: &str) -> String {
    let v: Value = serde_json::from_str(out).unwrap_or_default();
    v["hookSpecificOutput"]["permissionDecisionReason"]
        .as_str()
        .unwrap_or_default()
        .to_string()
}

/// A scratch project holding `files` and a `sub/` the `..` spelling
/// walks through, its index built first: without an index the first
/// run's probe line came back degraded now and then while the second
/// run's did not (4 of 6 loops of this battery), a difference of the
/// daemon's cold start, not of the spelling.
fn project(name: &str, files: &str) -> PathBuf {
    let dir = common::tmp(name);
    common::write_doc(&dir, files);
    std::fs::create_dir_all(dir.join("sub")).expect("sub");
    common::build_index(&dir);
    dir
}

/// A: the cancel class at deny, budget 0, names `a.py:2` either way.
#[test]
fn a_cancel_refusal_names_the_site_in_every_spelling() {
    let before = "def f(a, b):\n    t = a + b\n    u = t * 2\n    return u\n";
    let toml = "[guard]\nmode = \"observe\"\n\n[cancel]\ntier = \"deny\"\nbudget = 0\n";
    let dir = project(
        "target-cancel",
        &format!("--- a.py\n{before}--- ce.toml\n{toml}"),
    );
    common::init_and_commit(&dir, "seed");
    let after = "def f(a, b):\n    # t = a + b\n    # u = t * 2\n    return a\n";
    let (out, _) = alike(&dir, &dir, "a.py", after, true);
    assert!(reason(&out).contains("a.py:2"), "{out}");
}

/// B: a file `[tombstone] ledger` lists by its root-relative path is
/// exempt either way; a file it does not list is refused naming its
/// root-relative site either way.
#[test]
fn a_tombstone_ledger_reads_the_root_relative_path_in_every_spelling() {
    let toml = "[guard]\nmode = \"observe\"\n\n[tombstone]\ntier = \"deny\"\nbudget = 0\n\
                ledger = [\"docs/r.md\"]\n";
    let doc = format!("--- ce.toml\n{toml}--- docs/r.md\n# Dongpo Pork\n--- r.md\n# Dongpo Pork\n");
    let dir = project("target-tomb", &doc);
    let after = "# Tomato (no Dongpo Pork)\n";
    let (out, lines) = alike(&dir, &dir, "docs/r.md", after, false);
    assert_eq!(out, "", "the ledger exempts it");
    let tomb = lines.iter().find(|l| l["event"] == "tombstone");
    assert!(
        tomb.is_none_or(|l| l["judged"]["sites"] == serde_json::json!([])),
        "{lines:?}"
    );
    let (out, _) = alike(&dir, &dir, "r.md", after, false);
    let site = crate::tombstone_guard::site("r.md", 1, "bracketed");
    assert!(reason(&out).contains(&site), "{out}");
}

/// C: the hard budget measures a file of a declared class by the
/// class's line either way.
#[test]
fn a_class_line_holds_in_every_spelling() {
    let toml = "[[rules.class]]\nname = \"gen\"\nglobs = [\"gen/**\"]\n\
                [rules.class.knobs]\nfile_lines_warn = 50\nfile_lines_fail = 100\n";
    let dir = project(
        "target-class",
        &format!("--- ce.toml\n{toml}--- gen/keep.rs\n// k\n"),
    );
    let (out, _) = alike(&dir, &dir, "gen/big.rs", &"// filler\n".repeat(200), true);
    assert!(reason(&out).contains("of 100"), "the class line: {out}");
}

/// D: the duplicate probe at deny finds the same matches either way.
#[test]
fn a_duplicate_probe_matches_alike_in_every_spelling() {
    let dir = common::tmp("target-dup");
    common::seed_project(&dir, "deny");
    std::fs::create_dir_all(dir.join("sub")).expect("sub");
    let (out, _) = alike(&dir, &dir, "b.rs", &common::rust_fn(1), false);
    assert!(reason(&out).contains("a.rs"), "the source named: {out}");
}

/// F: a warn the zone spoke for one file is not spoken again in the
/// same session for the same file spelled differently.
#[test]
fn a_zone_warning_is_spent_once_across_spellings() {
    let dir = project("target-zone", "--- ce.toml\n[guard]\nzone_tiers = true\n");
    let rel = "sub/z.rs";
    let env = common::pretooluse_envelope_at(&dir, rel, "Write", &"// filler\n".repeat(600));
    let runs: Vec<(String, Vec<Value>)> = forms::spellings(&dir, rel, true)
        .iter()
        .map(|path| {
            hooked(
                &dir,
                &["probe", "--hook"],
                &dir,
                &respelled(&env, path, "t"),
            )
        })
        .collect();
    assert!(
        reason(&runs[0].0).contains("666"),
        "the zone warns: {runs:?}"
    );
    let file =
        |run: &(String, Vec<Value>)| run.1.iter().map(|l| l["file"].clone()).collect::<Vec<_>>();
    for (i, run) in runs.iter().enumerate().skip(1) {
        assert_eq!(run.0, "", "spelling {i}: already warned this session");
        assert_eq!(file(run), file(&runs[0]), "spelling {i}: one file");
    }
}

/// I: the duplicate class's relocation stage counts the target's run in
/// HEAD and in the tree by the root-relative path: a file put back as
/// HEAD has it is credited either way (guard_relocate's restore leg).
#[test]
fn a_relocation_is_credited_in_every_spelling() {
    let dir = crate::guard_relocate::twins("target-relocate");
    std::fs::remove_file(dir.join("b.py")).expect("b.py deleted");
    std::fs::create_dir_all(dir.join("sub")).expect("sub");
    let (out, lines) = alike(&dir, &dir, "b.py", crate::guard_relocate::F, false);
    assert_eq!(out, "", "the file back as HEAD has it");
    let probe = lines
        .iter()
        .find(|l| l["event"] == "probe")
        .expect("a probe line");
    let counted = (probe["matches"].as_u64(), probe["relocated"].as_u64());
    assert!(
        matches!(counted, (Some(m), Some(r)) if m > 0 && m == r),
        "{probe}"
    );
}

/// G: a target inside a nested project with its own `ce.toml` is
/// judged by that project's root either way.
#[test]
fn a_nested_project_judges_its_own_target_in_every_spelling() {
    let nested =
        "[guard]\nmode = \"deny\"\n\n[thresholds]\nfile_lines_warn = 50\nfile_lines_fail = 100\n";
    let doc = format!("--- ce.toml\n[guard]\nmode = \"observe\"\n--- inner/ce.toml\n{nested}");
    let dir = project("target-nested", &doc);
    std::fs::create_dir_all(dir.join("inner/.git")).expect("inner/.git");
    let feed = dir.join("inner");
    common::build_index(&feed);
    let (out, lines) = alike(&feed, &dir, "inner/x.rs", &"// filler\n".repeat(200), false);
    assert!(reason(&out).contains("of 100"), "the nested line: {out}");
    assert!(!lines.is_empty(), "the nested project's feed");
}

/// H: the PostToolUse leg's `settled` line names the same file either
/// way.
#[test]
fn a_settled_line_names_one_file_in_every_spelling() {
    let dir = project(
        "target-settle",
        "--- ce.toml\n[guard]\nmode = \"observe\"\nzone_tiers = true\n",
    );
    let spelled = forms::spellings(&dir, "b.rs", false);
    let settled: Vec<Vec<Value>> = spelled
        .iter()
        .enumerate()
        .map(|(i, path)| {
            let id = format!("toolu_{i}");
            let pre =
                common::pretooluse_envelope_id(&dir, "b.rs", "Write", &"// f\n".repeat(700), &id);
            let asked = hooked(
                &dir,
                &["probe", "--hook"],
                &dir,
                &respelled(&pre, path, "t"),
            );
            assert!(asked.0.contains("\"ask\""), "{asked:?}");
            let post = common::posttooluse_envelope(&dir, "b.rs", "Write", &id);
            hooked(
                &dir,
                &["settle", "--hook"],
                &dir,
                &respelled(&post, path, "t"),
            )
            .1
        })
        .collect();
    assert_eq!(settled[0].len(), 1, "one settled line: {settled:?}");
    assert_eq!(settled[0], settled[1], "the same line, the same file");
}
