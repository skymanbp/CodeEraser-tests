//! The UserPromptSubmit leg, `ce prompt --hook` (plan v2.36 step 2):
//! one `instruct` line of integers per prompt that reads a frame, keeps
//! a sentence or revokes a key; nothing on stdout and exit 0 on every
//! path; the prompt's text nowhere on disk, on stdout or on stderr; and
//! a later plain mention revoking an earlier instruction; a live key's
//! ticks (plan v2.36 step 3). Synthetic
//! text only — the exam's own prompts for the i06 pair.

use crate::common;
use codeeraser::tombstone::names::key;
use serde_json::{Value, json};
use std::path::Path;

/// One prompt through the hook: its whole output, the exit asserted 0
/// and stdout empty.
fn prompt(dir: &Path, stdin: &str) -> std::process::Output {
    let out = common::hook_output(dir, &["prompt", "--hook"], stdin, &[]);
    assert!(out.status.success(), "the prompt leg exits 0");
    assert!(out.stdout.is_empty(), "the prompt leg prints nothing");
    out
}

/// The feed's measured `instruct` lines (an unreadable envelope's
/// `degraded` trace is the gate's, not a reading).
fn instruct_lines(dir: &Path) -> Vec<Value> {
    common::observe_lines(dir)
        .into_iter()
        .filter(|l| l["event"] == "instruct" && l["degraded"] != true)
        .collect()
}

#[test]
fn an_instructing_prompt_leaves_one_line_of_integers() {
    let dir = common::tmp("prompt-hook-line");
    prompt(
        &dir,
        &common::prompt_envelope(&dir, "remove `old_flag` and 不要写树上的猴子"),
    );
    let lines = common::observe_lines(&dir);
    assert_eq!(lines.len(), 1, "{lines:?}");
    let line = &lines[0];
    let want = json!({
        "event": "instruct", "rev": 1,
        "names": [[key("old_flag"), 1, 1]],
        "wide": [[key("树上的猴子"), 5, 2, 8]],
        "revoked": [], "frames": 2, "kept": 0, "refused": 0, "index": "none",
        "schema": codeeraser::hookio::OBSERVE_SCHEMA, "session_id": "t",
        "ts_ms": line["ts_ms"],
    });
    assert_eq!(line, &want);
}

#[test]
fn every_path_is_silent_exits_zero_and_writes_only_what_it_reads() {
    let dir = common::tmp("prompt-hook-paths");
    prompt(
        &dir,
        &common::prompt_envelope(&dir, "hello there, how are you"),
    );
    prompt(&dir, "this is not a JSON envelope");
    prompt(&dir, &common::stop_envelope(&dir, false));
    assert!(instruct_lines(&dir).is_empty(), "no frame, no line");
    std::fs::write(dir.join("ce.toml"), "[tombstone]\ninstructions = false\n").expect("ce.toml");
    prompt(&dir, &common::prompt_envelope(&dir, "remove `old_flag`"));
    assert!(instruct_lines(&dir).is_empty(), "declined: nothing read");
    let away = std::env::temp_dir().join(format!("ce-prompt-unanchored-{}", std::process::id()));
    std::fs::create_dir_all(&away).expect("mkdir");
    let root = codeeraser::root::project_root(&away);
    assert!(
        !codeeraser::root::is_anchored(&root),
        "precondition: no anchor"
    );
    prompt(&away, &common::prompt_envelope(&away, "remove `old_flag`"));
    assert!(!away.join(".ce").exists(), "no project, no state");
    let _ = std::fs::remove_dir_all(&away);
}

/// Every file under `dir` (`.ce/**` and `.git/**` included).
fn every_file(dir: &Path) -> Vec<std::path::PathBuf> {
    let mut out = Vec::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        for e in std::fs::read_dir(&d).expect("read_dir").flatten() {
            let p = e.path();
            if p.is_dir() {
                stack.push(p);
            } else {
                out.push(p);
            }
        }
    }
    out
}

#[test]
fn the_prompt_text_reaches_no_file_and_no_stream() {
    let dir = common::tmp("prompt-hook-sentinel");
    common::seed_git_clone_repo(&dir, "observe");
    common::build_index(&dir);
    let sentinels = ["zqx_sentinel_one", "zqxsentinel", "猬猿獭貘鸮鹮"];
    let text = "remove `zqx_sentinel_one` and drop the zqxsentinel helper. 不要写猬猿獭貘鸮鹮";
    let mut stderr = prompt(&dir, &common::prompt_envelope(&dir, text)).stderr;
    let line = instruct_lines(&dir).pop().expect("an instruct line");
    assert_eq!(line["index"], "symbols", "{line}");
    // plan v2.36 step 3: two ticks, a write putting the names back as
    // residue (the hook's only; never landed), and the Stop audit
    for _ in 0..2 {
        stderr.extend(prompt(&dir, &common::prompt_envelope(&dir, "hello there")).stderr);
    }
    let residue = "# Notes\n\nzqx_sentinel_one is no longer needed. 猬猿獭貘鸮鹮不再需要。\n";
    let write = common::pretooluse_envelope_at(&dir, "notes.md", "Write", residue);
    stderr.extend(common::hook_output(&dir, &["probe", "--hook"], &write, &[]).stderr);
    let stop = common::stop_envelope(&dir, false);
    stderr.extend(common::hook_output(&dir, &["audit", "--hook"], &stop, &[]).stderr);
    common::shutdown_daemon(&dir);
    assert!(
        common::observe_lines(&dir)
            .iter()
            .any(|l| l["event"] == "tombstone"),
        "the residue write was measured"
    );
    let files = every_file(&dir);
    assert!(files.iter().any(|f| f.ends_with("observe.ndjson")));
    for s in sentinels {
        let hit = |bytes: &[u8]| bytes.windows(s.len()).any(|w| w == s.as_bytes());
        assert!(!hit(&stderr), "stderr carries `{s}`");
        for f in &files {
            let bytes = std::fs::read(f).expect("read");
            assert!(!hit(&bytes), "{} carries `{s}`", f.display());
        }
    }
}

#[test]
fn a_later_plain_mention_revokes_the_exam_pair() {
    let dir = common::tmp("prompt-hook-revoke");
    let case = crate::residue_cases::cases()
        .into_iter()
        .find(|c| c["id"] == "i06")
        .expect("exam case i06");
    let prompts: Vec<&str> = case["prompts"]
        .as_array()
        .expect("prompts")
        .iter()
        .filter_map(Value::as_str)
        .collect();
    for p in &prompts {
        prompt(&dir, &common::prompt_envelope(&dir, p));
    }
    let lines = instruct_lines(&dir);
    let fee = key("shipping_fee");
    assert_eq!(lines.len(), 2, "{lines:?}");
    assert_eq!(lines[0]["names"], json!([[fee, 2, 1]]), "{}", lines[0]);
    assert_eq!(lines[1]["revoked"], json!([fee]), "{}", lines[1]);
    assert_eq!(lines[1]["frames"], 0, "{}", lines[1]);
}

/// The clock (plan v2.36 step 3): while a key is live every prompt
/// leaves one line, a tick (empty tables, zero counters) when it reads
/// nothing; with the shipped lifetime 2 the third later prompt's tick
/// takes the key past it, and the fourth writes nothing.
#[test]
fn a_live_key_ticks_until_its_lifetime_runs_out() {
    let dir = common::tmp("prompt-hook-ticks");
    prompt(&dir, &common::prompt_envelope(&dir, "remove `old_flag`"));
    for _ in 0..4 {
        prompt(&dir, &common::prompt_envelope(&dir, "hello there"));
    }
    let lines = instruct_lines(&dir);
    assert_eq!(lines.len(), 4, "birth and three ticks: {lines:?}");
    let tick = |l: &Value| {
        [&l["names"], &l["wide"], &l["revoked"]] == [&json!([]); 3]
            && [&l["frames"], &l["kept"], &l["refused"]] == [&json!(0); 3]
    };
    assert!(lines[1..].iter().all(tick), "{lines:?}");
}

/// Plan v2.36 step 4: a prompt past `instruct_prompt_sentences` sentences
/// while a key is live leaves a tick carrying `long`; it renews nothing
/// though it spells the instruction again — the key ages as under plain
/// ticks (birth, the long tick, two ticks; the last prompt writes none).
#[test]
fn a_long_prompt_ticks_with_long_and_renews_nothing() {
    let dir = common::tmp("prompt-hook-long");
    let cap = codeeraser::tombstone::vocab::v().instruct_prompt_sentences;
    let long = "remove `old_flag`.\n".repeat(cap + 1);
    let said = [
        "remove `old_flag`",
        long.as_str(),
        "hello",
        "hello",
        "hello",
    ];
    said.iter()
        .for_each(|p| drop(prompt(&dir, &common::prompt_envelope(&dir, p))));
    let lines = instruct_lines(&dir);
    assert_eq!(lines.len(), 4, "{lines:?}");
    assert_eq!(lines[1]["long"], json!(true), "{}", lines[1]);
    assert_eq!(lines[1]["names"], json!([]), "{}", lines[1]);
    assert!(lines.iter().filter(|l| l["long"] == true).count() == 1);
}
