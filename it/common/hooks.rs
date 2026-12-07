//! Hook-side test plumbing: envelope builders per the captured
//! contract, the hook runner, and observe-feed readers. Split from
//! common/mod.rs when the §4.2 step-2 helpers pushed it past the
//! 300-line budget (E01: split before exemption).

use std::path::Path;
use std::process::{Command, Stdio};

use super::daemon::shutdown_daemon;

/// PreToolUse envelope per the captured contract: Write carries
/// `content`, Edit carries `new_string`.
pub fn pretooluse_envelope(dir: &Path, tool: &str, content: &str) -> String {
    pretooluse_envelope_at(dir, "b.rs", tool, content)
}

/// Same envelope with the target path chosen by the test (budget-rule
/// coverage needs targets other than b.rs).
pub fn pretooluse_envelope_at(dir: &Path, rel: &str, tool: &str, content: &str) -> String {
    pretooluse_envelope_id(dir, rel, tool, content, "t")
}

/// The same, under the tool call's own identity: the PostToolUse leg
/// joins its `settled` line to the event's lines by `tool_use_id`, so
/// the settle battery needs ids that differ.
pub fn pretooluse_envelope_id(
    dir: &Path,
    rel: &str,
    tool: &str,
    content: &str,
    id: &str,
) -> String {
    let input = if tool == "Write" {
        serde_json::json!({"content": content})
    } else {
        serde_json::json!({"old_string": "x", "new_string": content, "replace_all": false})
    };
    envelope_shell(dir, rel, tool, input, ("PreToolUse", id))
}

/// PostToolUse envelope per the hooks reference: the PreToolUse fields
/// under the same `tool_use_id`, plus the tool's own response, which
/// the settle leg never reads.
pub fn posttooluse_envelope(dir: &Path, rel: &str, tool: &str, id: &str) -> String {
    envelope_shell(dir, rel, tool, serde_json::json!({}), ("PostToolUse", id))
}

/// Edit envelope with the replaced span chosen by the test — the
/// novel-duplication rule subtracts old_string's own matches, so
/// batteries need to steer both sides of the replacement.
pub fn pretooluse_edit_envelope(dir: &Path, rel: &str, old: &str, new: &str) -> String {
    envelope_shell(
        dir,
        rel,
        "Edit",
        serde_json::json!({"old_string": old, "new_string": new, "replace_all": false}),
        ("PreToolUse", "t"),
    )
}

/// The one envelope scaffold (file_path/cwd spelling included) every
/// tool-event battery rides; `input` arrives without file_path and
/// gets it stamped here, `call` is the event name and the tool call's
/// id, and a PostToolUse envelope carries the response the tool gave.
fn envelope_shell(
    dir: &Path,
    rel: &str,
    tool: &str,
    mut input: serde_json::Value,
    call: (&str, &str),
) -> String {
    let file = dir.join(rel).display().to_string().replace('\\', "/");
    let cwd = dir.display().to_string().replace('\\', "/");
    input["file_path"] = serde_json::json!(file);
    let mut env = serde_json::json!({
        "session_id": "t", "transcript_path": "t", "cwd": cwd,
        "hook_event_name": call.0, "tool_name": tool,
        "tool_input": input, "tool_use_id": call.1
    });
    if call.0 == "PostToolUse" {
        env["tool_response"] = serde_json::json!({"filePath": file, "type": "update"});
    }
    env.to_string()
}

/// Run `ce probe --hook`, assert the decision tier, and hand back
/// the reason for content asserts — the one home for the
/// decision-JSON shape every guard test would otherwise copy.
/// Teardown is run_hook's (batch 9 P13), not a per-helper step.
pub fn expect_decision(dir: &Path, envelope: &str, want: &str) -> String {
    let out = run_hook(dir, &["probe", "--hook"], envelope);
    let v: serde_json::Value = serde_json::from_str(out.trim()).expect("decision json");
    assert_eq!(v["hookSpecificOutput"]["permissionDecision"], want);
    v["hookSpecificOutput"]["permissionDecisionReason"]
        .as_str()
        .expect("reason")
        .to_string()
}

/// A Write of `content` at `rel`, judged from a session rooted at
/// `dir`, must be DENIED with a reason naming `needle` — the
/// envelope-decision-needle stanza every budget-deny leg opened with
/// (the suite's own ratchet paired its third copy). Returns the reason.
pub fn expect_write_denied(dir: &Path, rel: &str, content: &str, needle: &str) -> String {
    let env = pretooluse_envelope_at(dir, rel, "Write", content);
    let reason = expect_decision(dir, &env, "deny");
    assert!(
        reason.contains(needle),
        "{rel}: denied for {needle}: {reason}"
    );
    reason
}

/// A project with a.rs indexed and a guard mode declared — the two
/// calls every PreToolUse battery opens with, in one place because two
/// batteries now open with them.
pub fn seed_project(dir: &Path, mode: &str) {
    super::seed_sources(dir, mode);
    super::build_index(dir);
}

/// The SessionStart health line: the envelope as Claude Code sends
/// it, `ce health --hook` run on it, the hook's whole answer and its
/// `additionalContext` handed back — the one home for every leg that
/// reads that line (health_plugin's mode / index / daemon words,
/// ui_lang's project-language pin).
pub fn session_start_line(dir: &Path) -> (serde_json::Value, String) {
    session_start_line_env(dir, &[])
}

/// The same line under named environment (update_e2e_notice's legs,
/// hooks_inert's missing core).
pub fn session_start_line_env(dir: &Path, env: &[(&str, &str)]) -> (serde_json::Value, String) {
    let envelope = serde_json::json!({
        "session_id": "t", "transcript_path": "t",
        "cwd": dir.display().to_string().replace('\\', "/"),
        "hook_event_name": "SessionStart"
    })
    .to_string();
    let out = run_hook_env(dir, &["health", "--hook"], &envelope, env);
    let v: serde_json::Value = serde_json::from_str(out.trim()).expect("json");
    let ctx = v["hookSpecificOutput"]["additionalContext"]
        .as_str()
        .expect("additionalContext")
        .to_string();
    (v, ctx)
}

/// Stop envelope; `stop_hook_active` = the loop-prevention flag.
pub fn stop_envelope(dir: &Path, stop_hook_active: bool) -> String {
    serde_json::json!({
        "session_id": "t", "transcript_path": "t",
        "cwd": dir.display().to_string().replace('\\', "/"),
        "hook_event_name": "Stop", "stop_hook_active": stop_hook_active
    })
    .to_string()
}

/// UserPromptSubmit envelope carrying `prompt` (synthetic text only):
/// the Stop envelope's session and cwd under the prompt event.
pub fn prompt_envelope(dir: &Path, prompt: &str) -> String {
    let mut env: serde_json::Value =
        serde_json::from_str(&stop_envelope(dir, false)).expect("envelope json");
    env["hook_event_name"] = "UserPromptSubmit".into();
    env["prompt"] = prompt.into();
    env.to_string()
}

/// Run a `ce` hook subcommand with the envelope piped to stdin.
/// Hooks are fail-open, so the exit must be 0; returns stdout.
/// The daemon a hook LAZILY spawns dies here too, BEFORE any assert
/// can panic (batch 9 P13): teardown lives where the daemon is
/// born, so no test can leak one against the linker — the batch-8
/// salvage (CE_DAEMON_IDLE_SECS=120, kept as a second fence) only
/// shortened that leak to two minutes on the panic path.
pub fn run_hook(dir: &Path, args: &[&str], stdin: &str) -> String {
    run_hook_env(dir, args, stdin, &[])
}

/// `run_hook` under named environment (the run_ce / run_ce_env
/// shape): the leg that arms the SessionStart update notice overrides
/// the harness's default opt-out here, and nothing else does.
///
/// A `probe` runs with its daemon already up. The duplicate-write leg
/// asks the daemon; started lazily by the hook, a cold one has to answer
/// inside the hook's two-second spawn window, and under the suite's load
/// it sometimes does not — the probe then fails open, and a leg about
/// the probe's answer reads an empty one. The daemon started here is the
/// one the hook would start (spawn_daemon_ready_as_hook: the hook's
/// environment, the same root); teardown below is unchanged, and the
/// guard reaps on a panic; a daemon that does not come up within the
/// readiness bound fails the test by name (common/daemon.rs `ready`).
/// A leg about the cold path itself never comes here: run_hook_cold.
pub fn run_hook_env(dir: &Path, args: &[&str], stdin: &str, env: &[(&str, &str)]) -> String {
    let _daemon = (args.first() == Some(&"probe"))
        .then(|| super::daemon::spawn_daemon_ready_as_hook(dir, env));
    run_hook_cold(dir, args, stdin, env)
}

/// A hook run with NO daemon started for it — the cold path, for the
/// legs that are about it (a cold daemon the hook starts itself, or one
/// that cannot be started): whatever the hook spawns, it spawns inside
/// its own window. Teardown as run_hook's.
pub fn run_hook_cold(dir: &Path, args: &[&str], stdin: &str, env: &[(&str, &str)]) -> String {
    let out = hook_output(dir, args, stdin, env);
    // confirmed gone at every root the hook could have judged (a
    // delegated write's daemon lives under the nested project), and
    // inert for daemon-free hooks (request_if_running never spawns);
    // before the assert so a red test cannot leak
    shutdown_daemon(dir);
    fail_open_stdout(out)
}

/// One hook run that neither starts nor tears down a daemon — for a leg
/// whose daemon a `DaemonGuard` already holds across several hooks (the
/// PostToolUse re-measure reaches a RUNNING daemon only), or whose
/// socket a stand-in holds (a cold leg: no daemon can come up), and
/// which then tears it down itself; `env` as in run_hook_env.
pub fn run_hook_alive(dir: &Path, args: &[&str], stdin: &str, env: &[(&str, &str)]) -> String {
    fail_open_stdout(hook_output(dir, args, stdin, env))
}

/// A hook's exit must be 0 (fail-open); its stdout.
fn fail_open_stdout(out: std::process::Output) -> String {
    assert!(out.status.success(), "hook must always exit 0 (fail-open)");
    String::from_utf8_lossy(&out.stdout).to_string()
}

/// One hook run's whole output, stderr included (the prompt leg's
/// privacy legs read it); no daemon started or torn down.
pub fn hook_output(
    dir: &Path,
    args: &[&str],
    stdin: &str,
    env: &[(&str, &str)],
) -> std::process::Output {
    use std::io::Write as _;
    let mut child = Command::new(env!("CARGO_BIN_EXE_ce"))
        .args(args)
        .env("CE_DAEMON_IDLE_SECS", "120")
        // no battery reaches the release index by accident (mod.rs)
        .env("CE_UPDATE_CHECK", "0")
        // the i18n charter's default road, the way cli_bare guards it:
        // an operator's ambient CE_LANG must not move a hook assertion.
        // A row that IS testing Chinese passes it in `env`, and .envs()
        // lands after this, so it still wins.
        .env_remove("CE_LANG")
        // the plugin's real data folder never reaches a hook leg (mod.rs)
        .env_remove("CLAUDE_PLUGIN_DATA")
        .envs(env.iter().copied())
        .current_dir(dir)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn hook");
    child
        .stdin
        .as_mut()
        .expect("stdin")
        .write_all(stdin.as_bytes())
        .expect("write envelope");
    child.wait_with_output().expect("wait")
}

/// The project's whole observe feed, parsed line by line (no feed =
/// no lines).
pub fn observe_lines(dir: &Path) -> Vec<serde_json::Value> {
    std::fs::read_to_string(dir.join(".ce/observe.ndjson"))
        .unwrap_or_default()
        .lines()
        .map(|l| serde_json::from_str(l).expect("ndjson"))
        .collect()
}

/// Last line of the project's observe feed, parsed as JSON.
pub fn last_observe(dir: &Path) -> serde_json::Value {
    observe_lines(dir).pop().expect("an observe line")
}

/// Run a hook expecting SILENCE and return the observe entry it
/// wrote, asserting the event discriminator and the ts_ms stamp —
/// the shared tail of every observe/degraded case.
pub fn silent_hook_observe(
    dir: &Path,
    args: &[&str],
    stdin: &str,
    event: &str,
) -> serde_json::Value {
    let out = run_hook(dir, args, stdin);
    assert!(out.trim().is_empty(), "must stay silent: {out}");
    let line = last_observe(dir);
    assert_eq!(line["event"], event, "feed discriminator");
    assert!(line["ts_ms"].as_u64().expect("ts_ms") > 0, "stamped");
    line
}
