//! The first replay round of the instruction source (plan v2.36 step 3;
//! it/residue_round_replay.rs). One session's prompts are read as the
//! prompt hook reads them (no index) and each leaves one line of the
//! half the fold reads (instruct::line; revocations read against every
//! key the session ever instructed — a line for every prompt only ages
//! an expired key further, so no live set differs from the hook's). At
//! every judged edit, for each lifetime of LIFETIMES, the binding set
//! the fold leaves, the edit measured against the session union with it
//! and judged with budget 0 over the core link; then the edit joins the
//! union. Counts only; each instructed site's identity (record stem and
//! tool_use id, never a text) goes to the private list.

use super::round_extra::Extra;
use super::stream::{Edit, Event};
use super::union::{Class, Union, classify};
use codeeraser::corelink::Link;
use codeeraser::scan::lang::Lang;
use codeeraser::tombstone::instruct::{Binding, Declared, Live, Reading, line, read, revoked};
use codeeraser::tombstone::vocab::v;
use codeeraser::tombstone::{Findings, Judged, Kind, Policy, names, wire};
use serde_json::Value;
use std::collections::BTreeSet;
use std::fs::File;
use std::io::{BufWriter, Write};

/// The lifetimes measured: the shipped one, and two counterfactuals.
pub const LIFETIMES: [&str; 3] = ["shipped", "20 prompts", "whole session"];

fn limits() -> [usize; 3] {
    [v().instruct_live_prompts, 20, usize::MAX]
}

/// The half of the `instruct` line one prompt leaves after `lines` —
/// the prompt hook's reading with no index, revocations read against
/// every key the session ever instructed (module doc), plain phrases
/// naming what `repo` declares — and the reading.
pub fn prompt_line(lines: &[Value], text: &str, repo: &dyn Declared) -> (Value, Reading) {
    let r = read(text, &Policy::default(), repo);
    let ever = Live::fold(lines, usize::MAX);
    (line(&r, &revoked(text, &ever, &r)), r)
}

/// The shipped bind mask (`instruct_bind_shapes`).
pub fn bind_shapes() -> u8 {
    u8::try_from(v().instruct_bind_shapes).unwrap_or(u8::MAX)
}

/// The age buckets of an instructed site's name, in prompts; the last
/// one = the row's first name is no live instructed key.
pub const AGES: [&str; 6] = ["0", "1", "2", "3-20", ">20", "unknown"];

/// Instructed sites (the core's `instructed` table): by source
/// (remove, avoid, both) and by surface kind (bracketed label, bare
/// label, prose).
#[derive(Default)]
pub struct Instructed {
    pub total: usize,
    pub by_source: [usize; 3],
    pub by_kind: [usize; 3],
}

impl Instructed {
    pub fn add(&mut self, f: &Findings, j: &Judged) {
        for r in j.instructed.iter().filter_map(|&i| f.rows.get(i)) {
            self.total += 1;
            self.by_source[source_slot(r.source)] += 1;
            self.by_kind[kind_slot(r.kind)] += 1;
        }
    }
}

fn source_slot(source: u8) -> usize {
    match source & 12 {
        4 => 0,
        8 => 1,
        _ => 2,
    }
}

fn kind_slot(k: Kind) -> usize {
    match k {
        Kind::Bracketed => 0,
        Kind::Bare => 1,
        Kind::Prose => 2,
    }
}

/// One lifetime's counts.
#[derive(Default)]
pub struct Lifetime {
    pub bound_events: usize,
    pub sites: Instructed,
    pub by_age: [usize; 6],
    pub avoid_bare: usize,
    /// (event, key) pairs live but GENERIC-only, and distinct such keys
    /// per session, summed.
    pub generic_pairs: usize,
    pub generic_keys: usize,
    /// Erased or session sites whose row also carries an instructed source.
    pub coincide: usize,
    pub over_instructed: usize,
}

#[derive(Default)]
pub struct Counts {
    pub measured: usize,
    pub lifetimes: [Lifetime; 3],
    /// Per run, not per lifetime: sessions where a prompt gave a name of
    /// a binding shape (`instruct_bind_shapes`); of those, sessions with
    /// a judged edit; judged edits after the session's first such name.
    pub bindable: [usize; 3],
}

/// One session's walk.
pub struct Walk<'a> {
    pub link: &'a mut Link,
    pub counts: &'a mut Counts,
    pub out: Option<&'a mut dyn Write>,
    lines: Vec<Value>,
    union: Union,
    generic: [BTreeSet<u64>; 3],
    /// A binding-shaped name has been given; judged edits so far, and
    /// of them those after it.
    bindable: bool,
    judged: [usize; 2],
    /// The step-4 readers (round_extra.rs).
    pub extra: Extra<'a>,
}

impl<'a> Walk<'a> {
    pub fn new(link: &'a mut Link, counts: &'a mut Counts, out: Option<&'a mut dyn Write>) -> Self {
        Walk {
            link,
            counts,
            out,
            lines: Vec::new(),
            union: Union::default(),
            generic: Default::default(),
            bindable: false,
            judged: [0, 0],
            extra: Extra::default(),
        }
    }

    pub fn event(&mut self, e: Event) {
        match e {
            Event::Prompt(text) => {
                let (l, r) = prompt_line(&self.lines, &text, self.extra.repo());
                self.bindable |= r.names.iter().any(|n| n.shapes & bind_shapes() != 0);
                self.lines.push(l);
            }
            Event::Summary => {}
            Event::Edit(edit) => {
                if let Class::Judged(lang) = classify(&edit) {
                    self.judged[0] += 1;
                    self.judged[1] += usize::from(self.bindable);
                    self.edit(&edit, lang);
                }
            }
        }
    }

    /// Every event `next` yields, then `finish`.
    pub fn drain(mut self, mut next: impl FnMut() -> Option<Event>) {
        while let Some(e) = next() {
            self.event(e);
        }
        self.finish();
    }

    /// The session's distinct GENERIC-only keys and its binding-shape
    /// counts join the counts.
    pub fn finish(self) {
        let b = &mut self.counts.bindable;
        b[0] += usize::from(self.bindable);
        b[1] += usize::from(self.bindable && self.judged[0] > 0);
        b[2] += self.judged[1];
        for (l, g) in self.counts.lifetimes.iter_mut().zip(&self.generic) {
            l.generic_keys += g.len();
        }
    }

    fn edit(&mut self, e: &Edit, lang: Lang) {
        self.counts.measured += 1;
        let shapes = bind_shapes();
        let mut done: Vec<(Binding, Findings, Judged)> = Vec::new();
        for (i, limit) in limits().into_iter().enumerate() {
            let live = Live::fold(&self.lines, limit);
            let b = if i == 0 {
                Binding::of_session(&self.lines)
            } else {
                live.binding(shapes)
            };
            let at = match done.iter().position(|(x, _, _)| *x == b) {
                Some(at) => at,
                None => {
                    let f = self.union.measure_bound(e, lang, &b);
                    let j = judge(self.link, &f);
                    done.push((b, f, j));
                    done.len() - 1
                }
            };
            let (b, f, j) = &done[at];
            for (&k, _) in live.keys.iter().filter(|(_, k)| k.shapes & shapes == 0) {
                self.counts.lifetimes[i].generic_pairs += 1;
                self.generic[i].insert(k);
            }
            self.tally(i, e, &live, b, f, j);
        }
        let (_, f, j) = &done[0];
        self.extra.edit(e, lang, self.union.session(), (f, j));
        self.union.fold(e, lang, f);
    }

    fn tally(&mut self, i: usize, e: &Edit, live: &Live, b: &Binding, f: &Findings, j: &Judged) {
        let l = &mut self.counts.lifetimes[i];
        l.bound_events += usize::from(!b.is_empty());
        l.sites.add(f, j);
        l.avoid_bare += j.avoid_bare;
        l.over_instructed += usize::from(j.over_instructed);
        let mut listed = Vec::new();
        for &s in &j.instructed {
            let age = f.rows.get(s).map_or(5, |r| age_slot(live, &r.name));
            l.by_age[age] += 1;
            listed.push((s, age, 0));
        }
        for &s in j.sites.iter().filter(|s| !j.instructed.contains(s)) {
            if f.rows.get(s).is_some_and(|r| r.source & 12 != 0) {
                l.coincide += 1;
                listed.push((s, 5, 1));
            }
        }
        if let Some(out) = self.out.as_mut() {
            for (s, age, coincide) in listed {
                let r = &f.rows[s];
                let row = (r.kind as u8, r.source, AGES[age], coincide);
                writeln!(out, "{}\t{}\t{}\t{:?}", LIFETIMES[i], e.stem, e.id, row)
                    .expect("the private site list is writable");
            }
        }
    }
}

/// The age bucket of the live instructed key a row's first name is.
fn age_slot(live: &Live, name: &str) -> usize {
    match live.keys.get(&names::key(name)).map(|k| k.age) {
        Some(a @ 0..=2) => a,
        Some(3..=20) => 3,
        Some(_) => 4,
        None => 5,
    }
}

/// The private list a variable names, created (None when unset).
pub fn private_list(var: &str) -> Option<BufWriter<File>> {
    let path = std::env::var_os(var)?;
    Some(BufWriter::new(
        File::create(path).expect("the private list"),
    ))
}

/// The private list written out.
pub fn flush(out: &mut Option<BufWriter<File>>) {
    if let Some(w) = out.as_mut() {
        w.flush().expect("the private list is written");
    }
}

/// The core's judgment with budget 0, or the empty one when no row.
pub fn judge(link: &mut Link, f: &Findings) -> Judged {
    if f.rows.is_empty() {
        return Judged::default();
    }
    wire::judge(link, f, Some(0)).unwrap_or_else(|why| panic!("core judgment failed: {why}"))
}
