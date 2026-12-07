//! Sample recall (first run in plan v2.36 step 4): the frozen residue
//! sample (v1) under the
//! shipped rules (it/residue_sample_recall.rs). Each sampled event is
//! measured the way the PreToolUse leg measures it — the session union
//! the event line records (keys only: the sample kept no wide map) and
//! the instruction binding the session's prompts before it leave under
//! the shipped fold (prompts read with no index, round.rs
//! `prompt_line`) — and judged by the core at budget 0.
//!
//! A labelled event with no site gets the FIRST reason that holds, in
//! this order (the truth file names no name, so the name-level reasons
//! are read off the measurement): 0 read blind (no before text); 1 a
//! fragment only; 2 no known name reaches the event (nothing erased
//! here, an empty union, an empty binding); 3 known names reach it but
//! no surface binds one (the floors or the spelling); 4 a prose surface
//! binds one but no surface carries a mark (nor, for an instructed
//! name, a negation); 5 other.

use super::instruct::NoIndex;
use super::round::{bind_shapes, judge, prompt_line};
use codeeraser::corelink::Link;
use codeeraser::scan::lang::Lang;
use codeeraser::tombstone::instruct::{Binding, Live, REMOVE};
use codeeraser::tombstone::{self, Findings, Judged, Kind, PairText, Policy, Session};
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::Path;

/// The truth rows printed, in order; `payload` rows are counted apart
/// from their labels, `unlabelled` holds the events with no label.
pub const GROUPS: [&str; 6] = [
    "erased-prose",
    "instructed-remove",
    "mark-vocabulary",
    "other",
    "payload",
    "unlabelled",
];

/// The no-site reasons, in the order the first one that holds is taken.
pub const REASONS: [&str; 6] = [
    "blind",
    "fragment",
    "no-known-name",
    "no-surface-binds",
    "no-mark",
    "other",
];

/// Site sources by wire bit: erased 1, session 2, remove 4, avoid 8.
pub const SOURCES: [&str; 4] = ["erased", "session", "instructed-remove", "instructed-avoid"];

/// One truth row's counts.
#[derive(Default, Clone)]
pub struct Group {
    pub events: usize,
    pub with_site: usize,
    pub by_source: [usize; 4],
    pub reasons: [usize; 6],
}

/// The instructed-remove positive: prompts before it, frames read in
/// them, remove names read (any shape), and per remove key live over
/// the whole session `[age, shapes, binds at the shipped lifetime, at
/// 20 prompts, over the whole session]`.
#[derive(Default)]
pub struct Positive {
    pub prompts_before: usize,
    pub frames: usize,
    pub remove_names: usize,
    pub keys: Vec<[usize; 5]>,
}

/// A private file's rows, one JSON object a line.
pub fn rows(path: &Path) -> Vec<Value> {
    let text = std::fs::read_to_string(path).expect("a private sample file");
    let one = |l: &str| serde_json::from_str::<Value>(l).expect("a JSON line");
    text.lines()
        .filter(|l| !l.trim().is_empty())
        .map(one)
        .collect()
}

/// The groups one truth row counts in.
pub fn groups(truth: &Value) -> Vec<usize> {
    if truth["payload"] == true {
        return vec![4];
    }
    let labels: Vec<&str> = truth["labels"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .collect();
    if labels.is_empty() {
        return vec![5];
    }
    labels
        .iter()
        .filter_map(|l| GROUPS.iter().position(|g| g == l))
        .collect()
}

/// The session's instruct lines after its first `n` prompts, and the
/// frames and remove names those prompts were read with.
pub fn lines_before(prompts: &[String], n: usize) -> (Vec<Value>, usize, usize) {
    let (mut lines, mut frames, mut remove) = (Vec::new(), 0, 0);
    for text in prompts.iter().take(n) {
        let (l, r) = prompt_line(&lines, text, &NoIndex);
        frames += r.frames;
        remove += r.names.iter().filter(|x| x.kind & REMOVE != 0).count();
        lines.push(l);
    }
    (lines, frames, remove)
}

/// One event measured and judged, and whether a binding set reached it.
pub struct Measured {
    pub f: Findings,
    pub j: Judged,
    pub live: bool,
}

/// One event measured and judged; None when its path is no judged
/// language.
pub fn measure(e: &Value, lines: &[Value], link: &mut Link) -> Option<Measured> {
    let s = |k: &str| e[k].as_str().unwrap_or_default();
    let lang = Lang::judged_path(Path::new(s("path")))?;
    let keys = e["union"].as_array().into_iter().flatten();
    let session = Session {
        keys: keys.filter_map(Value::as_u64).collect(),
        wide: BTreeMap::new(),
    };
    let pair = PairText {
        rel: s("path"),
        before: s("before"),
        after: s("after"),
        lang,
    };
    let binding = Binding::of_session(lines);
    let f = tombstone::measure(&[pair], &session, &binding, &Policy::default());
    let j = judge(link, &f);
    let live = !binding.is_empty();
    Some(Measured { f, j, live })
}

impl Group {
    /// One event's counts; `reason` = whether a no-site event takes a
    /// reason (labelled rows), `live` = whether a binding set reached it;
    /// returns the reason taken, if any.
    pub fn add(&mut self, e: &Value, m: &Measured, reason: bool) -> Option<usize> {
        let (f, j) = (&m.f, &m.j);
        self.events += 1;
        for r in j.sites.iter().filter_map(|&i| f.rows.get(i)) {
            for (b, slot) in self.by_source.iter_mut().enumerate() {
                *slot += usize::from(r.source & (1 << b) != 0);
            }
        }
        if !j.sites.is_empty() {
            self.with_site += 1;
            return None;
        }
        let why = reason.then(|| why(e, f, m.live))?;
        self.reasons[why] += 1;
        Some(why)
    }
}

/// The first no-site reason that holds (module doc).
fn why(e: &Value, f: &Findings, live: bool) -> usize {
    let empty = |k: &str| e[k].as_str().is_none_or(str::is_empty);
    let known = !f.erased.is_empty() || e["union"].as_array().is_some_and(|u| !u.is_empty());
    let bound: Vec<_> = f.rows.iter().filter(|r| r.names > 0).collect();
    let prose = bound.iter().any(|r| r.kind == Kind::Prose);
    let marked = bound
        .iter()
        .any(|r| r.marks > 0 || (r.source & 12 != 0 && r.negs > 0));
    if empty("before") {
        0
    } else if e["mode"] == "fragment" {
        1
    } else if !known && !live {
        2
    } else if bound.is_empty() {
        3
    } else if prose && !marked {
        4
    } else {
        5
    }
}

/// The instructed-remove positive's integers (`Positive`).
pub fn positive(prompts: &[String], n: usize) -> Positive {
    let (lines, frames, remove_names) = lines_before(prompts, n);
    let shapes = bind_shapes();
    let at = |limit: usize| Live::fold(&lines, limit).binding(shapes);
    let (two, twenty) = (Binding::of_session(&lines), at(20));
    let whole = at(usize::MAX);
    let mut keys: Vec<[usize; 5]> = Live::fold(&lines, usize::MAX)
        .keys
        .iter()
        .filter(|(_, k)| k.kind & REMOVE != 0)
        .map(|(key, k)| {
            let binds = |b: &Binding| usize::from(b.remove.contains(key));
            [
                k.age,
                usize::from(k.shapes),
                binds(&two),
                binds(&twenty),
                binds(&whole),
            ]
        })
        .collect();
    keys.sort_unstable();
    Positive {
        prompts_before: n,
        frames,
        remove_names,
        keys,
    }
}

/// A site row's integers as the private list carries them.
pub fn row_ints(f: &Findings, i: usize) -> [usize; 5] {
    let r = &f.rows[i];
    [
        r.kind as usize,
        r.marks,
        r.names,
        r.negs,
        usize::from(r.source),
    ]
}
