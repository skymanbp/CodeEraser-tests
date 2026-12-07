//! One session through the shipped tombstone rule, edit by edit, with
//! the session union kept the way the PreToolUse leg keeps it
//! (union.rs), every measurement with rows judged by the core.

use super::stream::{Edit, Event, Mode};
use super::tally::{Detail, Tally};
use super::union::{Class, Union, classify};
use codeeraser::corelink::Link;
use codeeraser::scan::lang::Lang;
use codeeraser::tombstone::{Judged, wire};

/// The state of one session's replay.
pub struct Session<'a> {
    pub ordinal: usize,
    pub link: &'a mut Link,
    pub tally: &'a mut Tally,
    pub detail: &'a mut Detail,
    union: Union,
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
            union: Union::default(),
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
            Event::Summary => self.tally.summaries += 1,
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
        match classify(e) {
            Class::Blind => self.tally.blind += 1,
            Class::Unapplied => self.tally.unapplied += 1,
            Class::Unjudged => self.tally.unjudged += 1,
            Class::Oversize => self.tally.oversize += 1,
            Class::Judged(lang) => self.judge(e, lang),
        }
    }

    /// Measure against the union, judge over the link, record, then
    /// fold the edit into the union.
    fn judge(&mut self, e: &Edit, lang: Lang) {
        let f = self.union.measure(e, lang);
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
        self.tally.revivals += self.union.fold(e, lang, &f);
    }
}
