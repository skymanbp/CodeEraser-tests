//! The instruction leg's walk and counts (it/residue_instruct_replay.rs;
//! plan v2.36 step 2): every real prompt read by the product's own
//! instruction reading (no index), the session's live instruction keys
//! kept the way the prompt hook keeps them (names join, a revoking
//! prompt's keys leave), and at every edit event the age of the newest
//! live instruction and the size of the live set. Counts only: no text,
//! key or path is printed.

use super::merge::Merged;
use super::sample::rank;
use super::stream::Event;
use codeeraser::tombstone::Policy;
use codeeraser::tombstone::instruct::{
    AVOID, Declared, Live, LiveKey, REMOVE, Reading, read, revoked,
};
use std::collections::{BTreeMap, BTreeSet};

/// The histogram buckets: 0, 1, 2–5, 6–20, more than 20.
pub const BUCKETS: [&str; 5] = ["0", "1", "2-5", "6-20", ">20"];

fn bucket(n: usize) -> usize {
    match n {
        0 | 1 => n,
        2..=5 => 2,
        6..=20 => 3,
        _ => 4,
    }
}

/// The three splits every per-kind count carries: any kind, remove,
/// avoid (a key instructed both ways counts in both).
pub const SPLITS: [&str; 3] = ["any", "remove", "avoid"];
const MASKS: [u8; 3] = [REMOVE | AVOID, REMOVE, AVOID];

/// No index: the replay reads as a repository without `.ce/index.db`.
pub struct NoIndex;

impl Declared for NoIndex {
    fn declares(&self, _: u64) -> bool {
        false
    }
    fn any(&self) -> bool {
        false
    }
}

/// One live key: its kind mask, the prompt it was last instructed in,
/// and its char count when it is one wide run.
struct Key {
    kind: u8,
    given: usize,
    wide: Option<usize>,
}

#[derive(Default)]
pub struct Counts {
    /// Sessions walked, and of them those that gave a name.
    pub sessions: [usize; 2],
    /// Prompts read; with a frame; frames; kept sentences; refused
    /// candidates; clipped prompts.
    pub prompts: [usize; 6],
    /// Names by kind bit (remove, avoid) and by shape bit (q, i, d, g).
    pub by_kind: [usize; 2],
    pub by_shape: [usize; 4],
    /// Frames per vocabulary entry, and of them the glued ones.
    pub entries: BTreeMap<&'static str, [usize; 2]>,
    pub edits: usize,
    pub sample_met: usize,
    pub sample_live: usize,
    /// [split][bucket]
    pub age_all: [[usize; 5]; 3],
    pub age_sample: [[usize; 5]; 3],
    pub size_all: [[usize; 5]; 3],
    pub revoking_prompts: usize,
    pub revoked: [usize; 3],
    pub live_at_end: [usize; 3],
    /// Sessions that gave an avoid name; their edit events, and of
    /// those the ones after the session's first avoid name.
    pub avoid_sessions: [usize; 3],
}

/// One session walked: prompts read, live keys kept, edits counted.
pub fn session(merged: &mut Merged, sample: &BTreeSet<u64>, c: &mut Counts) {
    let mut live: BTreeMap<u64, Key> = BTreeMap::new();
    let mut prompts = 0;
    let mut named = false;
    let (mut avoided, mut edits, mut after) = (false, 0, 0);
    while let Some((_, e)) = merged.next_event() {
        match e {
            Event::Prompt(text) => {
                prompts += 1;
                let r = read(&text, &Policy::default(), &NoIndex);
                prompt_counts(&r, c);
                revoke(&text, &r, &mut live, c);
                named |= !r.names.is_empty();
                avoided |= r.names.iter().any(|n| n.kind & AVOID != 0);
                for n in &r.names {
                    let k = live.entry(n.key).or_insert(Key {
                        kind: 0,
                        given: prompts,
                        wide: n.wide,
                    });
                    k.kind |= n.kind;
                    k.given = prompts;
                }
            }
            Event::Summary => {}
            Event::Edit(edit) => {
                edits += 1;
                after += usize::from(avoided);
                edit_counts(&live, prompts, sample.contains(&rank(&edit)), c);
            }
        }
    }
    c.sessions[0] += 1;
    c.sessions[1] += usize::from(named);
    if live.values().any(|k| k.kind & AVOID != 0) || avoided {
        c.avoid_sessions[0] += 1;
        c.avoid_sessions[1] += edits;
        c.avoid_sessions[2] += after;
    }
    for (i, m) in MASKS.iter().enumerate() {
        c.live_at_end[i] += live.values().filter(|k| k.kind & m != 0).count();
    }
}

fn prompt_counts(r: &Reading, c: &mut Counts) {
    let read = [
        1,
        usize::from(r.frames > 0),
        r.frames,
        r.kept,
        r.refused,
        usize::from(r.clipped),
    ];
    for (slot, n) in c.prompts.iter_mut().zip(read) {
        *slot += n;
    }
    for n in &r.names {
        for (b, slot) in c.by_kind.iter_mut().enumerate() {
            *slot += usize::from(n.kind & (1 << b) != 0);
        }
        for (b, slot) in c.by_shape.iter_mut().enumerate() {
            *slot += usize::from(n.shapes & (1 << b) != 0);
        }
    }
    for (entry, glued) in &r.entries {
        let e = c.entries.entry(entry).or_default();
        e[0] += 1;
        e[1] += usize::from(*glued);
    }
}

/// The live keys this prompt revokes leave, counted by their kinds.
fn revoke(text: &str, r: &Reading, live: &mut BTreeMap<u64, Key>, c: &mut Counts) {
    let mut set = Live::default();
    for (k, key) in live.iter() {
        let chars = key.wide;
        let live_key = LiveKey {
            chars,
            ..LiveKey::default()
        };
        set.insert(*k, live_key);
    }
    let gone = revoked(text, &set, r);
    c.revoking_prompts += usize::from(!gone.is_empty());
    for k in gone {
        if let Some(key) = live.remove(&k) {
            for (i, m) in MASKS.iter().enumerate() {
                c.revoked[i] += usize::from(key.kind & m != 0);
            }
        }
    }
}

/// One edit event: per split, the live set's size and — when any key of
/// the split is live — the age in prompts of the newest one.
fn edit_counts(live: &BTreeMap<u64, Key>, prompts: usize, sampled: bool, c: &mut Counts) {
    c.edits += 1;
    c.sample_met += usize::from(sampled);
    c.sample_live += usize::from(sampled && !live.is_empty());
    for (i, m) in MASKS.iter().enumerate() {
        let keys: Vec<&Key> = live.values().filter(|k| k.kind & m != 0).collect();
        c.size_all[i][bucket(keys.len())] += 1;
        if let Some(newest) = keys.iter().map(|k| k.given).max() {
            let age = bucket(prompts - newest);
            c.age_all[i][age] += 1;
            if sampled {
                c.age_sample[i][age] += 1;
            }
        }
    }
}
