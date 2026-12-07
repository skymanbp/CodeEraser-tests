//! The sample leg's pass 2 (REVIEW3): walks only the sessions the choice
//! names, in the same order and over the same fixed session list as pass
//! 1, and writes two private files — `events.jsonl` (the chosen events,
//! stratum order, rank order within; an event names its session and how
//! many of its prompts precede it) and `sessions.jsonl` (each session
//! that gave a written event, its prompts once, ordinal order). A chosen
//! rank pass 2 does not meet again is counted `vanished`, a chosen event
//! whose line would exceed 2 MiB is dropped and counted `oversize_line`;
//! neither is replaced.

use super::filters::FILTERS;
use super::merge::Merged;
use super::sample::{Walk, rank, walk_session};
use super::strata::{Cand, STRATA};
use super::stream::{Edit, Mode};
use super::union::Class;
use codeeraser::scan::lang::Lang;
use serde_json::json;
use std::collections::{BTreeMap, BTreeSet};
use std::io::{BufWriter, Write};
use std::path::Path;

/// The longest line `events.jsonl` takes.
const LINE_CAP: usize = 2 << 20;

pub struct Pass2 {
    /// rank → (stratum, filter bits) of every chosen event.
    chosen: BTreeMap<u64, (usize, u8)>,
    /// (stratum, rank) → the event's line.
    lines: BTreeMap<(usize, u64), String>,
    met: BTreeSet<u64>,
    sessions: BufWriter<std::fs::File>,
    oversize_line: usize,
}

impl Pass2 {
    pub fn new(dir: &Path, choice: &[Vec<Cand>]) -> Self {
        let chosen = choice
            .iter()
            .enumerate()
            .flat_map(|(s, cs)| cs.iter().map(move |c| (c.rank, (s, c.bits))))
            .collect();
        let file = std::fs::File::create(dir.join("sessions.jsonl")).expect("sessions.jsonl");
        Self {
            chosen,
            lines: BTreeMap::new(),
            met: BTreeSet::new(),
            sessions: BufWriter::new(file),
            oversize_line: 0,
        }
    }

    /// One chosen session: its chosen events' lines, then its prompts
    /// line when it gave a written event.
    pub fn session(&mut self, ordinal: usize, merged: &mut Merged) {
        let (chosen, lines, met) = (&self.chosen, &mut self.lines, &mut self.met);
        let mut wrote = 0;
        let mut over = 0;
        let walk = walk_session(ordinal, merged, |walk, e, class, subagent| {
            let Class::Judged(lang) = class else {
                return;
            };
            let r = rank(e);
            let Some(&(s, bits)) = chosen.get(&r) else {
                return;
            };
            met.insert(r);
            let line = line(r, s, bits, &record(walk, e, *lang, subagent));
            if line.len() > LINE_CAP {
                over += 1;
            } else {
                lines.insert((s, r), line);
                wrote += 1;
            }
        });
        self.oversize_line += over;
        if wrote > 0 {
            let prompts = serde_json::to_string(&walk.prompts).expect("strings serialize");
            writeln!(
                self.sessions,
                "{{\"session\":{ordinal},\"prompts\":{prompts}}}"
            )
            .expect("sessions.jsonl is writable");
        }
    }

    /// Write `events.jsonl`; returns [oversize_line, vanished].
    pub fn finish(mut self, dir: &Path) -> [usize; 2] {
        self.sessions.flush().expect("sessions.jsonl flushes");
        let mut out = String::new();
        for line in self.lines.values() {
            out.push_str(line);
            out.push('\n');
        }
        std::fs::write(dir.join("events.jsonl"), out).expect("the sample directory is writable");
        [self.oversize_line, self.chosen.len() - self.met.len()]
    }
}

/// The record body: everything but id, stratum and hits.
fn record(walk: &Walk, e: &Edit, lang: Lang, subagent: bool) -> String {
    let union: Vec<u64> = walk.union.keys().iter().copied().collect();
    json!({
        "session": walk.ordinal,
        "prompts_before": walk.prompts.len(),
        "origin": if subagent { "subagent" } else { "main" },
        "mode": if e.mode == Mode::Whole { "whole" } else { "fragment" },
        "path": e.path,
        "lang": lang.name(),
        "union": union,
        "before": e.before,
        "after": e.after,
    })
    .to_string()
}

/// One output line: id, stratum and hits first, then the body's fields.
fn line(rank: u64, stratum: usize, bits: u8, body: &str) -> String {
    let hits: Vec<&str> = FILTERS
        .iter()
        .enumerate()
        .filter(|(i, _)| bits & (1 << i) != 0)
        .map(|(_, f)| *f)
        .collect();
    let hits = serde_json::to_string(&hits).expect("a string list serializes");
    format!(
        "{{\"id\":\"{rank:016x}\",\"stratum\":\"{}\",\"hits\":{hits},{}",
        STRATA[stratum],
        &body[1..]
    )
}
