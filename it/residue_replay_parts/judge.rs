//! One session through the shipped tombstone rule, edit by edit, with
//! the session union kept the way the PreToolUse leg keeps it
//! (cli/src/guard/tombstone.rs `observe` and `session_keys`): each
//! edit is measured against the keys earlier applied edits erased; then
//! the keys it declares again leave the union and the keys it erased
//! (capped at `HASH_CAP`, as the feed line carries them) join it. Only
//! whole edits feed erasures into the union — a fragment's "erased"
//! names may be alive elsewhere in the file — while a fragment may
//! still revive a key, since a name it writes is alive.

use super::stream::{Edit, Event, Mode};
use super::tally::{Detail, Tally};
use codeeraser::corelink::Link;
use codeeraser::scan::lang::Lang;
use codeeraser::tombstone::texts::READ_CAP;
use codeeraser::tombstone::{self, HASH_CAP, Judged, PairText, Policy, wire};
use std::collections::BTreeSet;
use std::path::Path;

/// The state of one session's replay.
pub struct Session<'a> {
    pub ordinal: usize,
    pub link: &'a mut Link,
    pub tally: &'a mut Tally,
    pub detail: &'a mut Detail,
    union: BTreeSet<u64>,
    last_prompt: String,
}

impl<'a> Session<'a> {
    pub fn new(
        ordinal: usize,
        link: &'a mut Link,
        tally: &'a mut Tally,
        detail: &'a mut Detail,
    ) -> Self {
        Self {
            ordinal,
            link,
            tally,
            detail,
            union: BTreeSet::new(),
            last_prompt: String::new(),
        }
    }

    /// One event of the merged stream; `subagent` = it came from a
    /// subagent record. Prompts are collected and counted only: at this
    /// step no rule reads them. Every edit joins the one session union,
    /// whichever record it came from.
    pub fn event(&mut self, e: Event, subagent: bool) {
        match e {
            Event::Prompt(text) => {
                self.tally.prompts += 1;
                self.last_prompt = text;
            }
            Event::Edit(edit) => {
                if subagent {
                    self.tally.edits_subagent += 1;
                } else {
                    self.tally.edits_main += 1;
                }
                self.edit(&edit);
            }
        }
    }

    fn edit(&mut self, e: &Edit) {
        match (e.mode, Lang::judged_path(Path::new(&e.path))) {
            (Mode::Blind, _) => self.tally.blind += 1,
            (Mode::Unapplied, _) => self.tally.unapplied += 1,
            (_, None) => self.tally.unjudged += 1,
            // the hook reads an over-cap file as absent and measures nothing
            (_, Some(_)) if e.before.len() > READ_CAP => self.tally.oversize += 1,
            (_, Some(lang)) => self.judge(e, lang),
        }
    }

    /// Measure against the union, judge over the link, record, then
    /// fold the edit into the union.
    fn judge(&mut self, e: &Edit, lang: Lang) {
        let policy = Policy::default();
        let pair = PairText {
            rel: &e.path,
            before: &e.before,
            after: &e.after,
            lang,
        };
        let f = tombstone::measure(&[pair], &self.union, &policy);
        let j = if f.rows.is_empty() {
            Judged::default()
        } else {
            wire::judge(self.link, &f, None)
                .unwrap_or_else(|why| panic!("core judgment failed: {why}"))
        };
        let (mode, label) = match e.mode {
            Mode::Whole => (&mut self.tally.whole, "whole"),
            _ => (&mut self.tally.fragment, "fragment"),
        };
        mode.add(&f, &j);
        self.detail
            .sites((self.ordinal, label), &f, &j, &self.last_prompt);
        let declared = tombstone::declared_keys(&e.after, lang, &policy);
        let revived: Vec<u64> = self
            .union
            .intersection(&declared)
            .copied()
            .take(HASH_CAP)
            .collect();
        self.tally.revivals += revived.len();
        for k in &revived {
            self.union.remove(k);
        }
        if e.mode == Mode::Whole {
            self.union
                .extend(f.erased.iter().take(HASH_CAP).map(|n| n.key));
        }
    }
}
