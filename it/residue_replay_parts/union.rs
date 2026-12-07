//! The session union the PreToolUse leg keeps (cli/src/guard/tombstone.rs
//! `observe` and `session_keys`), mirrored once for every leg that walks
//! a session — the transcripts leg judges against it, the sample leg
//! records it. Each edit is measured against the keys earlier applied
//! edits erased; then the keys it declares again leave the union and the
//! keys it erased (capped at `HASH_CAP`, as the feed line carries them)
//! join it, the ones that are one wide run also by char count (the
//! feed's `erased_wide`). Only whole edits feed erasures into the union
//! — a fragment's "erased" names may be alive elsewhere in the file —
//! while a fragment may still revive a key, since a name it writes is
//! alive. The legs of steps 1 and 2 measure with no instruction source
//! (an empty binding set); the first round of step 3 hands its own.

use super::stream::{Edit, Mode};
use codeeraser::scan::lang::Lang;
use codeeraser::tombstone::instruct::Binding;
use codeeraser::tombstone::texts::READ_CAP;
use codeeraser::tombstone::{self, Findings, HASH_CAP, PairText, Policy, Session};
use std::collections::BTreeSet;
use std::path::Path;

/// Where an edit stands: outside the population (counted only), or
/// judged in a language.
pub enum Class {
    Blind,
    Unapplied,
    Unjudged,
    /// The hook reads an over-cap file as absent and measures nothing.
    Oversize,
    Judged(Lang),
}

pub fn classify(e: &Edit) -> Class {
    match (e.mode, Lang::judged_path(Path::new(&e.path))) {
        (Mode::Blind, _) => Class::Blind,
        (Mode::Unapplied, _) => Class::Unapplied,
        (_, None) => Class::Unjudged,
        (_, Some(_)) if e.before.len() > READ_CAP => Class::Oversize,
        (_, Some(lang)) => Class::Judged(lang),
    }
}

/// One session's erased keys.
#[derive(Default)]
pub struct Union {
    session: Session,
}

impl Union {
    pub fn keys(&self) -> &BTreeSet<u64> {
        &self.session.keys
    }

    /// The union as the measurement reads it (keys and wide keys).
    pub fn session(&self) -> &Session {
        &self.session
    }

    /// The shipped rule's measurement of one edit against the union.
    pub fn measure(&self, e: &Edit, lang: Lang) -> Findings {
        self.measure_bound(e, lang, &Binding::default())
    }

    /// The same with an instruction binding set.
    pub fn measure_bound(&self, e: &Edit, lang: Lang, binding: &Binding) -> Findings {
        let pair = PairText {
            rel: &e.path,
            before: &e.before,
            after: &e.after,
            lang,
        };
        tombstone::measure(&[pair], &self.session, binding, &Policy::default())
    }

    /// Fold a measured edit into the union; returns how many keys it
    /// revived.
    pub fn fold(&mut self, e: &Edit, lang: Lang, f: &Findings) -> usize {
        let declared = tombstone::declared_keys(&e.after, lang, &Policy::default());
        let s = &mut self.session;
        let revived: Vec<u64> = s
            .keys
            .intersection(&declared)
            .copied()
            .take(HASH_CAP)
            .collect();
        for k in &revived {
            s.keys.remove(k);
            s.wide.values_mut().for_each(|set| {
                set.remove(k);
            });
        }
        if e.mode == Mode::Whole {
            s.keys.extend(f.erased.iter().take(HASH_CAP).map(|n| n.key));
            for [k, c] in tombstone::erased_wide(f) {
                s.keys.insert(k);
                s.wide.entry(c as usize).or_default().insert(k);
            }
        }
        revived.len()
    }
}
