//! The frame trace (first run in plan v2.36 step 4;
//! it/residue_binding_trace.rs): what the
//! instruction reading binds, frame by frame, for arbitration. A prompt
//! is traced through the reading's own parts — `instruct::sentences`,
//! `slots::frames_of`, `walk::candidates`, `instruct::admit` — so the
//! spellings it bound or refused can be listed; the keys the trace binds
//! are checked against `instruct::read` on the same prompt (a mismatch
//! is counted, never expected). The stop reason of a slot's walk is read
//! off where the walk ended: STOPS below. An avoid frame
//! that does not open its clause is traced but not read (its would-be
//! names are refusals), and a prompt past `instruct_prompt_sentences`
//! sentences is traced as sentences with no frame at all.

use codeeraser::tombstone::Policy;
use codeeraser::tombstone::instruct::slots::{Frame, Slot, frames_of};
use codeeraser::tombstone::instruct::spans::Sentence;
use codeeraser::tombstone::instruct::walk::{Class, backward, breaks, candidates, class, forward};
use codeeraser::tombstone::instruct::{AVOID, Declared, admit, read, sentences};
use codeeraser::tombstone::names::key;
use codeeraser::tombstone::vocab::v;
use std::collections::BTreeSet;

/// Why a slot's walk stopped: another verb; a plain word after an item;
/// a clause break; the next (or, backward, the previous) frame; the end
/// (or start) of the sentence; leading plain words past `join_max`; an
/// object word (backward); no walk (a wide frame's own phrase alone).
pub const STOPS: [&str; 8] = [
    "verb",
    "plain-after-item",
    "clause-break",
    "frame",
    "sentence-edge",
    "past-join-max",
    "object-word",
    "no-walk",
];

/// One frame traced: its entry, kind, the names it bound (spelling,
/// kind, shape bit), the candidates refused, the stop reason, and
/// whether it is read (`read` false: an avoid frame not opening its
/// clause — what it would bind is in `bound`, and is no name).
pub struct FrameTrace {
    pub entry: &'static str,
    pub kind: u8,
    pub bound: Vec<(String, u8, u8)>,
    pub refused: Vec<String>,
    pub stop: usize,
    pub read: bool,
}

/// One sentence traced: its text, whether it was read as a keep
/// sentence, its frames.
pub struct SentenceTrace {
    pub text: String,
    pub keep: bool,
    pub frames: Vec<FrameTrace>,
}

/// A prompt traced, and whether the trace's bound keys are the keys
/// `instruct::read` gives the same prompt.
pub fn trace(prompt: &str, repo: &dyn Declared) -> (Vec<SentenceTrace>, bool) {
    let policy = Policy::default();
    let mut out = Vec::new();
    let mut keys = BTreeSet::new();
    let all = sentences(prompt).0;
    let long = all.len() > v().instruct_prompt_sentences;
    for text in all {
        let s = Sentence::new(text);
        let frames = frames_of(&s).filter(|_| !long);
        let traced: Vec<FrameTrace> = frames
            .iter()
            .flat_map(|fs| fs.iter().map(|f| frame(&s, fs, f, &policy, repo)))
            .collect();
        keys.extend(
            traced
                .iter()
                .filter(|f| f.read)
                .flat_map(|f| f.bound.iter().map(|b| key(&b.0))),
        );
        out.push(SentenceTrace {
            text: text.to_string(),
            keep: frames.is_none() && !long,
            frames: traced,
        });
    }
    let read_keys: BTreeSet<u64> = read(prompt, &policy, repo)
        .names
        .iter()
        .map(|n| n.key)
        .collect();
    (out, keys == read_keys)
}

fn frame(
    s: &Sentence,
    frames: &[Frame],
    f: &Frame,
    policy: &Policy,
    repo: &dyn Declared,
) -> FrameTrace {
    let mut t = FrameTrace {
        entry: f.entry,
        kind: f.kind,
        bound: Vec::new(),
        refused: Vec::new(),
        stop: stop(s, frames, f),
        read: f.kind != AVOID || f.initial,
    };
    for c in candidates(s, frames, f) {
        match admit(&c, policy, repo) {
            Some(shape) => t.bound.push((c.text, c.kind, shape)),
            None => t.refused.push(c.text),
        }
    }
    t
}

/// The stop reason of `f`'s slot (STOPS).
fn stop(s: &Sentence, frames: &[Frame], f: &Frame) -> usize {
    let limit = |from: usize| {
        let next = frames
            .iter()
            .map(|g| g.start)
            .filter(|&st| st >= from)
            .min();
        next.unwrap_or(s.w.len())
    };
    match f.slot {
        Slot::After(from) => ahead(s, from, limit(from), false),
        Slot::Wide {
            follow: Some(from), ..
        } => ahead(s, from, limit(from), true),
        Slot::Wide { follow: None, .. } => 7,
        Slot::Before(to) => {
            let low = frames.iter().map(|g| g.end).filter(|&e| e <= to).max();
            behind(s, to, low)
        }
    }
}

fn ahead(s: &Sentence, from: usize, limit: usize, listing: bool) -> usize {
    let (walk, k) = forward(s, from, limit, listing);
    if k >= s.w.len() {
        return 4;
    }
    if k == limit {
        return 3;
    }
    match class(s, k) {
        Class::Verb => 0,
        _ if k > 0 && breaks(s, k) => 2,
        _ if walk.listing => 1,
        _ => 5,
    }
}

fn behind(s: &Sentence, to: usize, low: Option<usize>) -> usize {
    let floor = low.unwrap_or(0);
    let (walk, k) = backward(s, to, floor);
    if k == floor {
        return if low.is_some() { 3 } else { 4 };
    }
    match class(s, k - 1) {
        _ if breaks(s, k) => 2,
        Class::Object => 6,
        Class::Verb => 0,
        _ if walk.listing => 1,
        _ => 5,
    }
}
