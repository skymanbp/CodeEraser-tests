//! The cancel replay's tally (it/residue_cancel_replay.rs, plan v2.36
//! steps 5 and 6 part B): one changeset at a time — a commit's pairs or
//! one transcript edit — measured by `cancel::measure_with`, each side's
//! flow judgment asked over the same link (`cancel::flowed::over`), and
//! judged by the core's cancel/1 at budget 0, then counted. Kinds 1-3
//! have their own cells (`cancel_six`). The cells hold every
//! candidate, sites or not (independent of the floors): kind 0 by its
//! tokens, its lines and the way they matched; kind 4's hollowed bodies
//! by their before tokens and the stub left; its parameter rows by the
//! fixed bit; and the near misses beside them. Each site's identity
//! goes to a list, its before / after window to a second list (for the
//! viewer), each `rearity` near miss's identity to a third; stdout gets
//! the integers alone (`print`). CE_CANCEL_KINDS (digits, e.g. `4`;
//! unset = every kind) keeps the rows of those kinds only: the others
//! are dropped before the judgment, so they are neither judged, counted
//! as candidates or sites, nor written to a list (`kept`).

use super::cancel_six::{Six, slot};
use codeeraser::cancel::stub::Class;
use codeeraser::cancel::{self, BIT_FIXED, BIT_PARAM, KIND_COMMENTED, Measured, Row, wire};
use codeeraser::corelink::Link;
use codeeraser::scan::lang::Lang;
use serde_json::{Value, json};
use std::io::Write;

/// One file of a changeset as the measurement reads it.
pub struct Pair<'a> {
    pub rel: &'a str,
    pub lang: Lang,
    pub before: &'a str,
    pub after: &'a str,
}

/// The token buckets of both kinds' cells.
const TOKENS0: [u32; 3] = [4, 8, 16];
const TOKENS4: [u32; 3] = [8, 16, 40];

fn bucket(n: u32, edges: &[u32; 3]) -> usize {
    edges.iter().filter(|&&e| n >= e).count()
}

/// What a leg counts.
#[derive(Default)]
pub struct Tally {
    pub events: usize,
    pub with_site: usize,
    pub pairs: [usize; 3],
    /// pairs where a line or a unit was dropped because it did not parse
    pub unparsed: usize,
    /// kinds 0 and 4
    pub candidates: [usize; 2],
    /// kinds 0 and 4
    pub sites: [usize; 2],
    /// kinds 1-3
    pub six: Six,
    /// kind 0: tokens {1-3, 4-7, 8-15, 16+} x lines {1, 2, 3+} x way {u, l, both}
    pub commented: [[[usize; 3]; 3]; 4],
    /// kind 4 (h): before tokens {<8, 8-15, 16-39, 40+} x stub {empty, silent, raiser}
    pub hollowed: [[usize; 3]; 4],
    /// kind 4 (p): by the fixed bit
    pub param: [usize; 2],
    /// far, const, unread, rearity
    pub near: [usize; 4],
    /// collapsed units by before tokens, kind 4 (h)'s buckets
    pub collapsed: [usize; 4],
}

/// The sinks a changeset writes to, by index: the site identities
/// (`SITES`), their windows (`HUNKS`), the `rearity` near misses'
/// identities (`REARITY`).
#[derive(Default)]
pub struct Lists<'w>(pub [Option<&'w mut dyn Write>; 3]);

pub const SITES: usize = 0;
pub const HUNKS: usize = 1;
pub const REARITY: usize = 2;

impl Tally {
    /// One changeset: every pair measured, the rows judged in one
    /// request, counted; `tag` is the changeset's identity on a list.
    pub fn changeset(
        &mut self,
        pairs: &[Pair<'_>],
        link: &mut Link,
        tag: &Value,
        lists: &mut Lists<'_>,
    ) {
        self.events += 1;
        let mut all = Measured::default();
        let mut owner = Vec::new();
        for (i, p) in pairs.iter().enumerate() {
            if !(cancel::commented_reads(p.lang) || cancel::shell_reads(p.lang)) {
                continue;
            }
            let mut flow = cancel::flowed::over(link);
            let m = cancel::measure_with(p.before, p.after, p.lang, &mut flow);
            self.pairs[0] += 1;
            self.pairs[1] += m.degraded;
            self.unparsed += m.unparsed;
            self.near_of(&m);
            write_rearity(lists, tag, p, &m.rearity);
            let rows: Vec<Row> = m.rows.into_iter().filter(kept).collect();
            owner.extend(std::iter::repeat_n(i, rows.len()));
            all.rows.extend(rows);
        }
        if all.rows.is_empty() {
            return;
        }
        let armed = cancel::leg::Armed::every("observe", 0);
        let judged =
            wire::judge(link, &all, &armed).unwrap_or_else(|why| panic!("cancel/1: {why}"));
        all.rows.iter().for_each(|r| self.cell(r));
        for &i in &judged.sites {
            let (row, pair) = (&all.rows[i], &pairs[owner[i]]);
            match slot(row) {
                Some(k) => self.six.site(row, k),
                None => self.sites[usize::from(row.kind != KIND_COMMENTED)] += 1,
            }
            write_site(lists, tag, pair, row);
        }
        self.with_site += usize::from(!judged.sites.is_empty());
    }

    fn near_of(&mut self, m: &Measured) {
        self.six.near_of(m);
        for (slot, n) in self
            .near
            .iter_mut()
            .zip([m.far, m.consts, m.unread, m.rearity.len()])
        {
            *slot += n;
        }
        for &t in &m.collapsed {
            self.collapsed[bucket(t, &TOKENS4)] += 1;
        }
    }

    /// One candidate's cell.
    fn cell(&mut self, r: &Row) {
        if let Some(k) = slot(r) {
            return self.six.cell(r, k);
        }
        if r.kind == KIND_COMMENTED {
            self.candidates[0] += 1;
            let lines = (r.old + r.new).clamp(1, 3) as usize - 1;
            let way = match (r.old, r.new) {
                (_, 0) => 0,
                (0, _) => 1,
                _ => 2,
            };
            self.commented[bucket(r.tokens, &TOKENS0)][lines][way] += 1;
            return;
        }
        self.candidates[1] += 1;
        if r.extra >> BIT_PARAM & 1 == 1 {
            self.param[(r.extra >> BIT_FIXED & 1) as usize] += 1;
            return;
        }
        let stub = match r.stub {
            Some(Class::Silent) => 1,
            Some(Class::Raiser) => 2,
            _ => 0,
        };
        self.hollowed[bucket(r.tokens, &TOKENS4)][stub] += 1;
    }
}

/// Whether a reading keeps the row: its kind among CE_CANCEL_KINDS's
/// digits, or the variable unset.
fn kept(row: &Row) -> bool {
    static KINDS: std::sync::OnceLock<Option<String>> = std::sync::OnceLock::new();
    let kinds = KINDS.get_or_init(|| std::env::var("CE_CANCEL_KINDS").ok());
    kinds
        .as_deref()
        .is_none_or(|k| k.contains(char::from(b'0' + row.kind)))
}

/// One identity line per `rearity` near miss (its after line).
fn write_rearity(lists: &mut Lists<'_>, tag: &Value, pair: &Pair<'_>, lines: &[usize]) {
    if let Some(o) = lists.0[REARITY].as_mut() {
        for &line in lines {
            writeln!(o, "{}", json!({"at": tag, "path": pair.rel, "line": line})).expect("written");
        }
    }
}

/// A site's identity line and its window line.
fn write_site(lists: &mut Lists<'_>, tag: &Value, pair: &Pair<'_>, row: &Row) {
    let ints = [u32::from(row.kind), row.tokens, row.old, row.new, row.extra];
    if let Some(o) = lists.0[SITES].as_mut() {
        let line =
            json!({"at": tag, "path": pair.rel, "line": row.line, "kind": row.kind, "row": ints});
        writeln!(o, "{line}").expect("written");
    }
    if let Some(o) = lists.0[HUNKS].as_mut() {
        let (before, after) = window(pair, row.line);
        let line = json!({"at": tag, "path": pair.rel, "line": row.line, "kind": row.kind,
            "row": ints, "before": before, "after": after});
        writeln!(o, "{line}").expect("written");
    }
}

/// The after lines from six before the site to thirty after it, and the
/// before lines the diff aligns with that span, each as `n: text`.
fn window(pair: &Pair<'_>, line: usize) -> (Vec<String>, Vec<String>) {
    let (b, a): (Vec<&str>, Vec<&str>) =
        (pair.before.lines().collect(), pair.after.lines().collect());
    let (a0, a1) = (line.saturating_sub(6).max(1), (line + 30).min(a.len()));
    let (changed, _) = codeeraser::fourclass::changed(pair.before, pair.after);
    let kept = changed.kept(b.len(), a.len());
    let b0 = kept.iter().rev().find(|k| k.1 <= a0).map_or(1, |k| k.0);
    let b1 = kept.iter().find(|k| k.1 >= a1).map_or(b.len(), |k| k.0);
    let numbered = |lines: &[&str], from: usize, to: usize| -> Vec<String> {
        (from..=to.min(lines.len()))
            .map(|n| format!("{n}: {}", lines[n - 1]))
            .collect()
    };
    (numbered(&b, b0, b1), numbered(&a, a0, a1))
}

/// The tally's integers, under a heading.
pub fn print(head: &str, t: &Tally) {
    println!("{head}: events {}, with a site {}", t.events, t.with_site);
    println!(
        "  pairs read {}, degraded {}, unread {}, unparsed {}",
        t.pairs[0], t.pairs[1], t.pairs[2], t.unparsed
    );
    println!(
        "  candidates commented {} shell {}; sites commented {} shell {}",
        t.candidates[0], t.candidates[1], t.sites[0], t.sites[1]
    );
    for (i, tok) in ["1-3", "4-7", "8-15", "16+"].iter().enumerate() {
        let cells: Vec<String> = t.commented[i]
            .iter()
            .map(|w| format!("{}/{}/{}", w[0], w[1], w[2]))
            .collect();
        println!(
            "  commented tokens {tok}: lines 1 / 2 / 3+ (u/l/both) {}",
            cells.join("  ")
        );
    }
    for (i, tok) in ["<8", "8-15", "16-39", "40+"].iter().enumerate() {
        let h = t.hollowed[i];
        println!(
            "  hollowed before tokens {tok}: empty {} silent {} raiser {}; collapsed {}",
            h[0], h[1], h[2], t.collapsed[i]
        );
    }
    println!("  param free {} fixed {}", t.param[0], t.param[1]);
    let [far, consts, unread, rearity] = t.near;
    println!("  near misses: far {far}, const {consts}, unread {unread}, rearity {rearity}");
    super::cancel_six::print(&t.six);
}
