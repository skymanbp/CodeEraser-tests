//! Mark candidates (first run in plan v2.36 step 4;
//! it/residue_evidence_cells.rs): counterfactuals of this instrument
//! only — the vocabulary does not move. Over the prose rows that bind a
//! known name and carry no mark today, a row containing a candidate is a
//! site that candidate would add: the candidates of the design booklet
//! §4.5, then five more. And the comment-leader column: a markless row
//! that carries a mark once every leader token inside its sentence is
//! dropped. Until the step-4 follow-up a sentence over several comment
//! lines kept each later line's leader (`used /// to` was no mark) and
//! the column counted the sites that fix would add; since the product
//! reads comment lines without their leaders (scan/leader.rs) it is an
//! agreement check that must read 0.

use codeeraser::tombstone::Row;
use codeeraser::tombstone::frames::marks;
use std::io::Write;

/// The §4.5 candidates: the name printed, and its spellings (the
/// optional `backward` is two spellings of one candidate).
pub const CANDIDATES: [(&str, &[&str]); 9] = [
    (
        "kept for (backward) compatibility",
        &["kept for compatibility", "kept for backward compatibility"],
    ),
    (
        "for backward compatibility",
        &["for backward compatibility"],
    ),
    ("deprecated", &["deprecated"]),
    ("legacy", &["legacy"]),
    ("formerly", &["formerly"]),
    ("保留以兼容", &["保留以兼容"]),
    ("兼容旧", &["兼容旧"]),
    ("已废弃", &["已废弃"]),
    ("暂时保留", &["暂时保留"]),
];

/// Five more, each its own one spelling.
pub const MORE: [&str; 5] = ["retired", "superseded", "退役", "已退役", "no longer"];

/// The comment leaders the column drops. A second spelling, independent
/// of the product's `[scan]` `comment_leaders` on purpose: the column
/// compares the two readings, so a new language's leaders go in both.
pub const LEADERS: [&str; 7] = ["///", "//!", "//", "--", "#", "*", ";"];

/// Every candidate, the §4.5 ones then the five, as (name, spellings).
fn all() -> impl Iterator<Item = (&'static str, &'static [&'static str])> {
    let more = MORE.iter().map(|m| (*m, std::slice::from_ref(m)));
    CANDIDATES.iter().copied().chain(more)
}

/// The sentence with every whitespace-delimited leader token dropped.
pub fn unled(text: &str) -> String {
    let kept: Vec<&str> = text
        .split_whitespace()
        .filter(|w| !LEADERS.contains(w))
        .collect();
    kept.join(" ")
}

/// What the candidates add over one corpus.
#[derive(Default)]
pub struct Candidates {
    pub adds: [usize; 14],
    /// Markless rows that carry a mark once the leaders are dropped.
    pub leader: usize,
}

impl Candidates {
    /// One markless prose row binding a known name: each candidate it
    /// contains, and the leader split; `tag` names the event in the
    /// private lists (marks, leader).
    pub fn row(&mut self, tag: &str, r: &Row, text: &str, outs: [Option<&mut dyn Write>; 2]) {
        let [mut marks_out, leader_out] = outs;
        for (c, (name, spellings)) in all().enumerate() {
            if spellings.iter().any(|s| contains(text, s)) {
                self.adds[c] += 1;
                if let Some(o) = marks_out.as_mut() {
                    let line = serde_json::json!([tag, r.file, r.line, name, r.source, text]);
                    writeln!(o, "{line}").expect("the private list is writable");
                }
            }
        }
        if marks(text) == 0 && marks(&unled(text)) > 0 {
            self.leader += 1;
            if let Some(o) = leader_out {
                let line = serde_json::json!([tag, r.file, r.line, r.source, text]);
                writeln!(o, "{line}").expect("the private leader list is writable");
            }
        }
    }

    /// The candidates' table, integers and vocabulary entries only.
    pub fn print(&self) {
        let adds: Vec<String> = all()
            .zip(self.adds)
            .map(|((c, _), n)| format!("{c} {n}"))
            .collect();
        println!("  sites each candidate would add: {}", adds.join("; "));
        let already: Vec<String> = MORE
            .iter()
            .map(|c| format!("{c} {}", marks(c) > 0))
            .collect();
        println!(
            "  the five more, already a mark today: {}",
            already.join("; ")
        );
        println!(
            "  sites dropping the comment leaders inside a sentence would add: {}",
            self.leader
        );
    }
}

/// Whether `text` holds `spelling`: an ASCII one at word boundaries,
/// case folded (as `frames::marks` reads the English marks), a Chinese
/// one as a substring.
pub fn contains(text: &str, spelling: &str) -> bool {
    if !spelling.is_ascii() {
        return text.contains(spelling);
    }
    let lower = text.to_lowercase();
    let clean = |c: Option<char>| c.is_none_or(|c| !c.is_alphanumeric() && c != '_');
    lower.match_indices(spelling).any(|(at, m)| {
        clean(lower[..at].chars().next_back()) && clean(lower[at + m.len()..].chars().next())
    })
}
