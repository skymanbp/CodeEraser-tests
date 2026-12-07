//! The session union the PreToolUse leg keeps (cli/src/guard/tombstone.rs
//! `observe` and `session_keys`), mirrored once for every leg that walks
//! a session — the transcripts leg judges against it, the sample leg
//! records it. Each edit is measured against the keys earlier applied
//! edits erased; then the keys it declares again leave the union and the
//! keys it erased (capped at `HASH_CAP`, as the feed line carries them)
//! join it. Only whole edits feed erasures into the union — a fragment's
//! "erased" names may be alive elsewhere in the file — while a fragment
//! may still revive a key, since a name it writes is alive.

use super::stream::{Edit, Mode};
use codeeraser::scan::lang::Lang;
use codeeraser::tombstone::texts::READ_CAP;
use codeeraser::tombstone::{self, Findings, HASH_CAP, PairText, Policy};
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
    keys: BTreeSet<u64>,
}

impl Union {
    pub fn keys(&self) -> &BTreeSet<u64> {
        &self.keys
    }

    /// The shipped rule's measurement of one edit against the union.
    pub fn measure(&self, e: &Edit, lang: Lang) -> Findings {
        let pair = PairText {
            rel: &e.path,
            before: &e.before,
            after: &e.after,
            lang,
        };
        tombstone::measure(&[pair], &self.keys, &Policy::default())
    }

    /// Fold a measured edit into the union; returns how many keys it
    /// revived.
    pub fn fold(&mut self, e: &Edit, lang: Lang, f: &Findings) -> usize {
        let declared = tombstone::declared_keys(&e.after, lang, &Policy::default());
        let revived: Vec<u64> = self
            .keys
            .intersection(&declared)
            .copied()
            .take(HASH_CAP)
            .collect();
        for k in &revived {
            self.keys.remove(k);
        }
        if e.mode == Mode::Whole {
            self.keys
                .extend(f.erased.iter().take(HASH_CAP).map(|n| n.key));
        }
        revived.len()
    }
}
