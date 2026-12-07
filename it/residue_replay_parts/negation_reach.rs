//! Negation reach and site places (first run in plan v2.36 step 4;
//! it/residue_evidence_cells.rs): over the prose rows the evidence
//! cells read (evidence_cells.rs) — the rows by
//! (marks, negs) with `negs` counted at reach 0, 2 and unlimited (the
//! instrument rebuilds a row's bound names as the candidate reading binds
//! them — this changeset's erased names and the session's — and counts
//! with `instruct::negs_near`; its count at the table's reach is checked
//! against the row's own `negs`); the rows of the cell (marks 0, negs >= 1)
//! at the shipped reach listed privately, and those whose source is
//! erased or session counted apart (a counterfactual: the erased rule
//! does not read `negs`); and the shipped rule's sites listed privately
//! with where each site's file lives now.

use super::evidence_cells::Measured;
use codeeraser::tombstone::instruct::{negs_near, wide_spelled};
use codeeraser::tombstone::names::{key, spelled_all};
use codeeraser::tombstone::{Findings, Row, Session};
use std::collections::BTreeSet;
use std::io::Write;
use std::path::Path;

/// The reaches the cells are counted at; the middle one is the table's.
pub const REACHES: [usize; 3] = [0, 2, usize::MAX];

/// Where a site's file lives now, by its path as recorded.
pub const PLACES: [&str; 4] = [
    "git work tree with ce.toml",
    "git work tree without ce.toml",
    "outside any git work tree",
    "gone",
];

/// The wire's erased and session source bits.
const ERASED_OR_SESSION: u8 = 3;

#[derive(Default)]
pub struct Near {
    /// Rows by reach: [reach][marks >= 1][negs >= 1].
    pub cells: [[[usize; 2]; 2]; 3],
    /// Rows binding more than one name, by the row's own `negs` >= 1.
    pub multi: [usize; 2],
    /// Rows whose rebuilt count at the table's reach is not the row's
    /// `negs` (a row bound by an instruction name the rebuild does not
    /// read, or a mismatch; never expected on these corpora).
    pub disagree: usize,
    /// Rows (marks 0, negs >= 1); of them, source erased or session.
    pub negated: usize,
    pub erased_or_session: usize,
    /// The shipped rule's sites by PLACES.
    pub places: [usize; 4],
}

impl Near {
    /// One prose row binding a known name, its sentence `text`.
    pub fn row(&mut self, e: &Measured, r: &Row, text: &str, out: Option<&mut dyn Write>) {
        if r.names > 1 {
            self.multi[usize::from(r.negs > 0)] += 1;
        }
        let bound = bound(text, e.findings, e.session);
        for (at, &reach) in REACHES.iter().enumerate() {
            let negs = negs_near(text, &bound, reach);
            self.cells[at][usize::from(r.marks > 0)][usize::from(negs > 0)] += 1;
            if reach == REACHES[1] {
                self.disagree += usize::from(negs != r.negs);
            }
        }
        if r.marks > 0 || r.negs == 0 {
            return;
        }
        self.negated += 1;
        self.erased_or_session += usize::from(r.source & ERASED_OR_SESSION != 0);
        if let Some(o) = out {
            let line = serde_json::json!([e.tag, r.file, r.line, r.source, r.names, r.negs, text]);
            writeln!(o, "{line}").expect("the private negs list is writable");
        }
    }

    /// One site of the shipped rule (a transcript run only): where its
    /// file lives, and the private line.
    pub fn site(&mut self, e: &Measured, r: &Row, text: &str, out: Option<&mut dyn Write>) {
        self.places[place(Path::new(&r.file), None)] += 1;
        if let Some(o) = out {
            let ints = [
                r.kind as usize,
                r.marks,
                r.names,
                r.negs,
                usize::from(r.source),
            ];
            let line = serde_json::json!([e.tag, r.file, r.line, text, ints]);
            writeln!(o, "{line}").expect("the private site list is writable");
        }
    }
}

/// The known names a sentence spells, one per key, as the candidate
/// reading binds them (tombstone::candidates `bound_names`, without the
/// instruction binding): the erased and session keys through the word
/// windows, the erased wide names by substring, the session's wide names
/// through the wide windows.
fn bound(text: &str, f: &Findings, session: &Session) -> Vec<(u64, String)> {
    let erased: BTreeSet<u64> = f.erased.iter().map(|n| n.key).collect();
    let known = |k: u64| erased.contains(&k) || session.keys.contains(&k);
    let wide = f
        .erased
        .iter()
        .filter(|n| n.wide && text.contains(&n.text))
        .map(|n| n.text.clone());
    let mut seen = BTreeSet::new();
    spelled_all(text, known)
        .into_iter()
        .chain(wide)
        .map(|n| (key(&n), n))
        .chain(wide_spelled(text, &session.wide))
        .filter(|(k, _)| seen.insert(*k))
        .collect()
}

/// PLACES index of a path: gone when it is no file now; else by the
/// nearest ancestor holding `.git` (a directory or a gitfile), and
/// whether a `ce.toml` stands in a directory from the file's own up to
/// that work tree's root. The ascent stops below `ceiling` when one is
/// given (a control's fixture root).
pub fn place(path: &Path, ceiling: Option<&Path>) -> usize {
    if !path.is_file() {
        return 3;
    }
    let mut toml = false;
    let below = |d: &&Path| ceiling.is_none_or(|c| *d != c);
    for dir in path.ancestors().skip(1).take_while(below) {
        toml |= dir.join("ce.toml").is_file();
        if dir.join(".git").exists() {
            return if toml { 0 } else { 1 };
        }
    }
    2
}

/// The reach and place tables, integers only.
pub fn print(n: &Near, private: bool) {
    let names = ["0", "2 (the table's)", "unlimited"];
    for (cells, name) in n.cells.iter().zip(names) {
        let [[a, b], [c, d]] = cells;
        println!("  rows at reach {name}: (0,0) {a}, (0,>=1) {b}, (>=1,0) {c}, (>=1,>=1) {d}");
    }
    println!(
        "  rows binding more than one name: negs 0 {}, negs >=1 {}; rows whose rebuilt reach-2 count is not the row's negs {}",
        n.multi[0], n.multi[1], n.disagree
    );
    println!(
        "  rows (marks 0, negs >= 1) at the table's reach {}; of them source erased or session {} (a counterfactual: the erased rule does not read negs)",
        n.negated, n.erased_or_session
    );
    if private {
        let places = crate::residue_round_replay::named(&PLACES, &n.places, " ", "; ");
        println!("  sites by where the file lives now: {places}");
    }
}
