//! Positive controls for the first replay round's two routes (plan
//! v2.36 step 3): a counter that has never counted reads no zero. Both
//! run on synthetic text only, through the instruments' own code with
//! a real core link — the private route's `Walk`
//! (residue_replay_parts/round.rs) over a record written here in the
//! format its stream reader parses, and the commit-title route's
//! `commit` (it/tombstone_subject_replay.rs) over a scratch history.

use crate::common;
use crate::residue_filters::record;
use crate::residue_replay_parts::round::{Counts, Walk};
use crate::tombstone_replay::tombstone_link;
use crate::tombstone_subject_replay::{self as subject, commit};
use serde_json::{Value, json};

/// The residue the edit writes: an instructed name with a mark.
const RESIDUE: &str = "# Notes\n\nretry_count is no longer needed.\n";

/// A user row carrying a typed prompt.
pub(crate) fn said(text: &str) -> Value {
    json!({"type": "user", "message": {"content": text}})
}

/// A Write of `content` to `path` (a new file when `before` is None):
/// the assistant's call and the user row answering it, with the
/// `toolUseResult` a main record holds.
pub(crate) fn written(path: &str, before: Option<&str>, content: &str) -> [Value; 2] {
    let id = "toolu_control";
    let input = json!({"file_path": path, "content": content});
    let call = json!({"type": "tool_use", "id": id, "name": "Write", "input": input});
    let result = match before {
        None => json!({"filePath": path, "type": "create", "content": content}),
        Some(b) => {
            json!({"filePath": path, "type": "update", "content": content, "originalFile": b})
        }
    };
    let answer = json!({"type": "tool_result", "tool_use_id": id});
    [
        json!({"type": "assistant", "message": {"content": [call]}}),
        json!({"type": "user", "toolUseResult": result, "message": {"content": [answer]}}),
    ]
}

/// One synthetic session — the instruction, `between` plain prompts,
/// the residue write — walked through the round's `Walk`.
fn walked(between: usize) -> Counts {
    let mut rows = vec![said("remove `retry_count`")];
    rows.extend((0..between).map(|_| said("go on")));
    rows.extend(written("notes.md", None, RESIDUE));
    let text: String = rows.iter().map(|r| format!("{r}\n")).collect();
    let mut reader = record(&format!("round-control-{between}"), &text);
    let (mut link, mut counts) = (tombstone_link(), Counts::default());
    let walk = Walk::new(&mut link, &mut counts, None);
    walk.drain(|| reader.next_event().map(|(_, e)| e));
    counts
}

/// The instructed site the round counts, at the shipped lifetime when
/// the edit follows the instruction, and only at the longer lifetimes
/// three prompts later (age bucket 3-20).
#[test]
fn the_private_route_counts_an_instructed_site_by_source_kind_and_age() {
    let c = walked(0);
    let l = &c.lifetimes[0];
    let read = (c.measured, c.bindable, l.bound_events, l.sites.total);
    assert_eq!(read, (1, [1, 1, 1], 1, 1));
    let rest = (
        l.sites.by_source,
        l.sites.by_kind,
        l.by_age,
        l.over_instructed,
    );
    assert_eq!(rest, ([1, 0, 0], [0, 0, 1], [1, 0, 0, 0, 0, 0], 1));
    let later = walked(3);
    let [shipped, twenty, _] = &later.lifetimes;
    let read = (shipped.sites.total, twenty.sites.total, twenty.by_age);
    assert_eq!(read, (0, 1, [0, 0, 0, 1, 0, 0]));
}

/// A scratch history: a seed declaring `retry_count`, a commit that
/// removes it (`Remove retry_count`), and one that erases nothing named
/// `spare_helper` (`Remove \`spare_helper\``); each commit adds the
/// residue sentence to the notes and argues it in the body.
fn history() -> (std::path::PathBuf, Vec<String>) {
    let dir = common::tmp("subject-control");
    let seed = "--- src/lib.rs\npub fn keep() -> u32 {\n    1\n}\n\npub fn retry_count() -> u32 {\n    3\n}\n--- notes.md\n# Notes\n\nSome notes.\n";
    common::write_doc(&dir, seed);
    common::init_and_commit(&dir, "seed");
    let steps = [
        (
            "retry_count",
            "Remove retry_count",
            "--- src/lib.rs\npub fn keep() -> u32 {\n    1\n}\n",
        ),
        ("spare_helper", "Remove `spare_helper`", ""),
    ];
    let mut notes = String::from("# Notes\n\nSome notes.\n");
    for (name, title, code) in steps {
        notes.push_str(&format!("\n{name} is no longer needed.\n"));
        common::write_doc(&dir, &format!("{code}--- notes.md\n{notes}"));
        common::commit_all(&dir, &format!("{title}\n\n{name} is no longer used."));
    }
    let mut shas = common::first_parent(&dir, "HEAD");
    shas.truncate(2);
    shas.reverse();
    (dir, shas)
}

/// The commit-title route's counts per commit: read, framed, names; the
/// instructed sites (total, by source, by kind); the erased or session
/// sites; commits with an instructed site; message rows kept out.
fn tally(c: &subject::Counts) -> [usize; 11] {
    let s = &c.sites;
    let [r, a, b] = s.by_source;
    let [k0, k1, k2] = s.by_kind;
    let (read, framed, names) = (c.read, c.framed, c.names);
    [
        read,
        framed,
        names,
        s.total,
        r,
        a + b,
        k0 + k1,
        k2,
        c.erased_sites,
        c.with_site,
        c.kept_out,
    ]
}

/// An erased name the subject also names is the erased source's site,
/// never an instructed one (the notes and the body: two sites); a
/// quoted name the commit erases nowhere is an instructed site in the
/// notes, and the body arguing it is the one message row kept out. The
/// subject line itself is no site either way: `Remove X` is no absence
/// frame of a label, and as prose it carries no mark or negation.
#[test]
fn the_commit_title_route_splits_erased_and_instructed_sites() {
    let (dir, shas) = history();
    let mut link = tombstone_link();
    let got: Vec<[usize; 11]> = shas
        .iter()
        .map(|sha| {
            let mut c = subject::Counts::default();
            commit(&dir, sha, &mut link, &mut c, None);
            tally(&c)
        })
        .collect();
    let want = vec![
        [1, 1, 1, 0, 0, 0, 0, 0, 2, 0, 0],
        [1, 1, 1, 1, 1, 0, 0, 1, 0, 1, 1],
    ];
    assert_eq!(got, want);
}
