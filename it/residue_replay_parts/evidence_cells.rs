//! Evidence cells (first run in plan v2.36 step 4;
//! it/residue_evidence_cells.rs): the prose rows that bind a known
//! name, over one judged measurement — by (marks >= 1, negs >= 1), and
//! for the cell (marks = 0, negs >= 1) the negation table entry that
//! matched, attributed the way `instruct::negs` counts the whole
//! sentence (a mismatch with its count is counted); the same rows at
//! other negation reaches and the shipped rule's sites with their places
//! (negation_reach.rs); the markless rows read by the mark candidates
//! (mark_candidates.rs).

use super::mark_candidates::Candidates;
use super::negation_reach::Near;
use codeeraser::tombstone::frames::{Word, words};
use codeeraser::tombstone::instruct::negs;
use codeeraser::tombstone::surfaces::{added, prose};
use codeeraser::tombstone::vocab::{entries, has, v};
use codeeraser::tombstone::{Findings, Judged, Kind, PairText, Row, Session};
use std::collections::BTreeMap;
use std::io::Write;

/// One judged measurement: the pairs, the findings, the core's judgment,
/// and the tag naming the event in the private lists (a commit, or a
/// record stem and tool_use id).
pub struct Measured<'a> {
    pub pairs: &'a [PairText<'a>],
    /// The session's erased keys before this event (empty for a commit).
    pub session: &'a Session,
    pub findings: &'a Findings,
    pub judged: &'a Judged,
    pub tag: &'a str,
}

/// The private lists a scan writes, each when its variable names one:
/// the candidate marks' sites, the leader split's sites, the (marks 0,
/// negs >= 1) rows, the shipped rule's sites.
#[derive(Default)]
pub struct Lists<'a> {
    pub marks: Option<&'a mut dyn Write>,
    pub leader: Option<&'a mut dyn Write>,
    pub negs: Option<&'a mut dyn Write>,
    pub sites: Option<&'a mut dyn Write>,
}

/// A list as a writer for one call.
fn sink<'b>(list: &'b mut Option<&mut dyn Write>) -> Option<&'b mut dyn Write> {
    list.as_mut().map(|w| &mut **w as &mut dyn Write)
}

/// What the scan counts over one corpus.
#[derive(Default)]
pub struct RowScan {
    pub events: usize,
    pub sites: usize,
    /// Prose rows binding a known name; of them those whose sentence
    /// was not found again (never expected).
    pub rows: usize,
    pub unfound: usize,
    /// [marks >= 1][negs >= 1]
    pub cells: [[usize; 2]; 2],
    pub candidates: Candidates,
    pub neg_entries: BTreeMap<String, usize>,
    pub neg_mismatch: usize,
    /// The reach cells and the sites (negation_reach.rs); `places` =
    /// count the sites by where their files live (a transcripts run).
    pub near: Near,
    pub places: bool,
}

impl RowScan {
    /// One judged measurement.
    pub fn add(&mut self, m: &Measured, lists: &mut Lists) {
        self.events += 1;
        self.sites += m.judged.sites.len();
        for r in m
            .judged
            .sites
            .iter()
            .filter_map(|&s| m.findings.rows.get(s))
        {
            if self.places {
                let text = sentence(m.pairs, r).unwrap_or_else(|| r.excerpt.clone());
                self.near.site(m, r, &text, sink(&mut lists.sites));
            }
        }
        let bound = m
            .findings
            .rows
            .iter()
            .filter(|r| r.kind == Kind::Prose && r.names > 0);
        for r in bound {
            self.rows += 1;
            let Some(text) = sentence(m.pairs, r) else {
                self.unfound += 1;
                continue;
            };
            self.cells[usize::from(r.marks > 0)][usize::from(r.negs > 0)] += 1;
            if r.marks == 0 && r.negs > 0 {
                self.negations(&text);
            }
            self.near.row(m, r, &text, sink(&mut lists.negs));
            if r.marks == 0 {
                let outs = [sink(&mut lists.marks), sink(&mut lists.leader)];
                self.candidates.row(m.tag, r, &text, outs);
            }
        }
    }

    fn negations(&mut self, text: &str) {
        let found = neg_entries(text);
        self.neg_mismatch += usize::from(found.len() != negs(text));
        for e in found {
            *self.neg_entries.entry(e).or_default() += 1;
        }
    }
}

/// The added sentence a row was read from: its file's pair, its start
/// line, and its excerpt (a line may hold several sentences).
fn sentence(pairs: &[PairText], r: &Row) -> Option<String> {
    let p = pairs.iter().find(|p| p.rel == r.file)?;
    let lines = added(p).lines;
    let excerpt = |s: &str| {
        s.chars()
            .take(r.excerpt.chars().count())
            .collect::<String>()
    };
    prose(p, &lines)
        .into_iter()
        .find(|s| s.start == r.line && excerpt(&s.text) == r.excerpt)
        .map(|s| s.text)
}

/// The negation entries one sentence matches, one per counted word, in
/// `instruct::negs` order: `table:entry`.
pub fn neg_entries(sentence: &str) -> Vec<String> {
    let t = v();
    let w = words(sentence);
    let phrases: Vec<(&str, Vec<Word>)> = entries(t.avoid_neg_en)
        .map(|p| (p, words(p)))
        .filter(|(_, p)| !p.is_empty())
        .collect();
    let (mut i, mut out) = (0, Vec::new());
    while i < w.len() {
        if let Some((p, ws)) = phrases.iter().find(|(_, p)| w[i..].starts_with(p)) {
            out.push(format!("avoid_neg_en:{p}"));
            i += ws.len();
            continue;
        }
        out.extend(word_entry(&w[i]));
        i += 1;
    }
    out
}

/// The entry one word negates by, alone.
fn word_entry(w: &Word) -> Option<String> {
    let t = v();
    let ascii = [
        ("negations", t.negations),
        ("en_prefix", t.en_prefix),
        ("en_suffix", t.en_suffix),
    ];
    match w {
        Word::Ascii(a) => ascii
            .iter()
            .find(|(_, table)| has(table, a))
            .map(|(name, _)| format!("{name}:{a}")),
        Word::Wide(r) if has(t.negations, r) => Some(format!("negations:{r}")),
        Word::Wide(r) => {
            let tables = [
                (
                    "avoid_neg_zh",
                    entries(t.avoid_neg_zh).find(|x| r.contains(x)),
                ),
                ("zh_prefix", entries(t.zh_prefix).find(|p| r.starts_with(p))),
                ("zh_suffix", entries(t.zh_suffix).find(|s| r.ends_with(s))),
            ];
            let hit = tables.into_iter().find_map(|(n, e)| e.map(|e| (n, e)));
            hit.map(|(n, e)| format!("{n}:{e}"))
        }
        _ => None,
    }
}

/// The scan's table, integers and vocabulary entries only.
pub fn print(label: &str, s: &RowScan) {
    println!(
        "{label}: events {}, sites today {}; prose rows binding a known name {} (sentence not found {})",
        s.events, s.sites, s.rows, s.unfound
    );
    let [[m0n0, m0n1], [m1n0, m1n1]] = s.cells;
    println!(
        "  rows by (marks, negs): (0,0) {m0n0}, (0,>=1) {m0n1}, (>=1,0) {m1n0}, (>=1,>=1) {m1n1}"
    );
    s.candidates.print();
    let entries: Vec<String> = s
        .neg_entries
        .iter()
        .map(|(e, n)| format!("{e} {n}"))
        .collect();
    println!(
        "  (0,>=1) rows by negation entry (mismatches with negs {}): {}",
        s.neg_mismatch,
        entries.join(", ")
    );
}
