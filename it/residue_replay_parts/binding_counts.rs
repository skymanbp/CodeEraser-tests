//! The binding trace's counts (first run in plan v2.36 step 4;
//! it/residue_binding_trace.rs): every prompt traced
//! (frame_trace.rs) and read twice — with no index, and with the names the
//! session's judged edits so far declare (round_extra.rs `Declaring`) —
//! counted, and each sentence with a frame (its frames in one record)
//! or read as a keep sentence written to the private list.

use super::frame_trace::{STOPS, trace};
use super::instruct::NoIndex;
use super::prompt_sizes::Sizes;
use super::round_extra::Declaring;
use codeeraser::tombstone::Policy;
use codeeraser::tombstone::instruct::slots::frames_of;
use codeeraser::tombstone::instruct::spans::Sentence;
use codeeraser::tombstone::instruct::{AVOID, Declared, read, sentences};
use codeeraser::tombstone::names::key;
use serde_json::json;
use std::collections::BTreeSet;
use std::io::Write;

/// What the first pass and the shape comparison count.
#[derive(Default)]
pub struct Bindings {
    pub prompts: usize,
    pub sentences: usize,
    pub keeps: usize,
    pub frames: usize,
    /// The reading's names (no index) by shape mask, and by kind mask.
    pub by_mask: [usize; 16],
    pub by_kind: [usize; 4],
    /// Sentences whose frames bound more than one distinct name.
    pub multi: usize,
    pub stops: [usize; 8],
    /// Prompts whose traced keys are not the reading's (never expected).
    pub mismatch: usize,
    /// Second pass: prompts read while the session's declared set was
    /// non-empty; names admitted only with that set, names whose shape
    /// mask changes with it, and names it drops (a plain phrase the
    /// generic floors admit is no name once the set is non-empty).
    pub declared_prompts: usize,
    pub admitted: usize,
    pub reshaped: usize,
    pub dropped: usize,
    /// Avoid frames read, the reading's avoid names (no index) by
    /// shape mask, and the prompts by size (prompt_sizes.rs).
    pub avoid_frames: usize,
    pub avoid_by_mask: [usize; 16],
    /// Avoid frames not read as they do not open their clause; prompts
    /// past the sentence cap.
    pub not_initial: usize,
    pub long: usize,
    /// The avoid frames inside the long prompts (read by neither rule
    /// now), by whether the clause rule alone would read them:
    /// [not initial, initial].
    pub long_avoid: [usize; 2],
    pub sizes: Sizes,
}

impl Bindings {
    /// One prompt: `session` and `ordinal` name it in the private list.
    pub fn prompt(
        &mut self,
        (session, ordinal): (&str, usize),
        text: &str,
        declared: &Declaring,
        mut out: Option<&mut dyn Write>,
    ) {
        self.prompts += 1;
        self.sizes.add(text);
        if read(text, &Policy::default(), &NoIndex).long {
            self.long += 1;
            self.long_avoid_frames(text);
        }
        let (traced, agrees) = trace(text, &NoIndex);
        self.mismatch += usize::from(!agrees);
        for s in &traced {
            self.sentences += 1;
            self.keeps += usize::from(s.keep);
            let read: Vec<_> = s.frames.iter().filter(|f| f.read).collect();
            self.frames += read.len();
            self.not_initial += s.frames.len() - read.len();
            self.avoid_frames += read.iter().filter(|f| f.kind & AVOID != 0).count();
            let keys: BTreeSet<u64> = read
                .iter()
                .flat_map(|f| f.bound.iter().map(|b| key(&b.0)))
                .collect();
            self.multi += usize::from(keys.len() > 1);
            for f in &read {
                self.stops[f.stop] += 1;
            }
            // a sentence with no frame that is no keep sentence is no record
            let Some(o) = out.as_mut().filter(|_| s.keep || !s.frames.is_empty()) else {
                continue;
            };
            let frames: Vec<_> = s
                .frames
                .iter()
                .map(|f| json!([f.entry, f.kind, f.bound, f.refused, STOPS[f.stop], f.read]))
                .collect();
            let row = json!({"session": session, "prompt": ordinal, "sentence": s.text, "keep": s.keep, "frames": frames});
            writeln!(o, "{row}").expect("the private list is writable");
        }
        self.compare(text, declared);
    }

    /// The clause rule alone over a long prompt: its avoid frames by
    /// `initial`.
    fn long_avoid_frames(&mut self, text: &str) {
        for s in sentences(text).0 {
            let frames = frames_of(&Sentence::new(s)).unwrap_or_default();
            for f in frames.iter().filter(|f| f.kind == AVOID) {
                self.long_avoid[usize::from(f.initial)] += 1;
            }
        }
    }

    /// The reading with no index against the reading with the session's
    /// declared names.
    fn compare(&mut self, text: &str, declared: &dyn Declared) {
        let policy = Policy::default();
        let first = read(text, &policy, &NoIndex).names;
        for n in &first {
            self.by_mask[usize::from(n.shapes & 15)] += 1;
            self.by_kind[usize::from(n.kind & 3)] += 1;
            if n.kind & AVOID != 0 {
                self.avoid_by_mask[usize::from(n.shapes & 15)] += 1;
            }
        }
        self.declared_prompts += usize::from(declared.any());
        let second = read(text, &policy, declared).names;
        for n in &second {
            match first.iter().find(|m| m.key == n.key) {
                None => self.admitted += 1,
                Some(m) if m.shapes != n.shapes => self.reshaped += 1,
                Some(_) => {}
            }
        }
        self.dropped += first
            .iter()
            .filter(|m| !second.iter().any(|n| n.key == m.key))
            .count();
    }
}
