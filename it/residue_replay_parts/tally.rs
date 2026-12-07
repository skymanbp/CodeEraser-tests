//! The replay's counts and its private detail. Stdout gets integers
//! only; anything that could carry a path, a name or a sentence of a
//! session record goes to the file `CE_RESIDUE_OUT` names, when set.

use codeeraser::tombstone::{Findings, Judged, Kind};
use std::collections::BTreeMap;
use std::io::Write;

/// The counts of one judged mode (whole or fragment).
#[derive(Debug, Default)]
pub struct ModeTally {
    pub events: usize,
    pub with_rows: usize,
    pub with_sites: usize,
    pub degraded: usize,
    pub sites: BTreeMap<&'static str, usize>,
    pub exempt: BTreeMap<&'static str, usize>,
}

impl ModeTally {
    pub fn add(&mut self, f: &Findings, j: &Judged) {
        self.events += 1;
        self.with_rows += usize::from(!f.rows.is_empty());
        self.with_sites += usize::from(!j.sites.is_empty());
        self.degraded += usize::from(f.degraded_pairs > 0);
        for r in f.judged_rows(j) {
            *self.sites.entry(kind_name(r.kind)).or_default() += 1;
        }
        for e in &f.exempt {
            *self.exempt.entry(e.why.name()).or_default() += 1;
        }
    }

    fn print(&self, label: &str) {
        println!(
            "{label}: events {}, with rows {}, with sites {}, bounded diffs {}; sites {:?}; exemptions {:?}",
            self.events, self.with_rows, self.with_sites, self.degraded, self.sites, self.exempt
        );
    }
}

/// The kind's spelling in the printout (the replay's own words; the
/// feed's are the core's `kind_names`).
fn kind_name(k: Kind) -> &'static str {
    match k {
        Kind::Bracketed => "label-bracketed",
        Kind::Bare => "label-bare",
        Kind::Prose => "prose",
    }
}

/// Everything the transcripts leg counts.
#[derive(Debug, Default)]
pub struct Tally {
    pub sessions: usize,
    /// Sessions skipped: a project folder `CE_RESIDUE_EXCLUDE` names;
    /// a record modified within `CE_RESIDUE_QUIET_MINUTES`.
    pub excluded: usize,
    pub live: usize,
    /// Subagent records read (beside each session's top-level record).
    pub subagent_records: usize,
    /// Records that could not be opened, top-level or subagent.
    pub unreadable: usize,
    pub prompts: usize,
    /// Continuation summaries skipped (stream.rs `Event::Summary`).
    pub summaries: usize,
    pub edits_main: usize,
    pub edits_subagent: usize,
    pub blind: usize,
    pub unapplied: usize,
    pub unrun: usize,
    pub unjudged: usize,
    pub oversize: usize,
    pub revivals: usize,
    pub whole: ModeTally,
    pub fragment: ModeTally,
}

impl Tally {
    pub fn print(&self) {
        let edits = self.whole.events
            + self.fragment.events
            + self.blind
            + self.unapplied
            + self.unjudged
            + self.oversize;
        assert_eq!(
            edits,
            self.edits_main + self.edits_subagent,
            "every edit has one origin"
        );
        println!(
            "residue replay (transcripts): sessions {}, excluded sessions {}, subagent records {} (unreadable records {}), prompts {} (continuation summaries skipped {})",
            self.sessions,
            self.excluded,
            self.subagent_records,
            self.unreadable,
            self.prompts,
            self.summaries
        );
        println!(
            "edits {} (main {}, subagent {}) — whole {}, fragment {}, blind {}, unapplied {}, unjudged {}, oversize {}; unrun {}; revivals {}",
            edits,
            self.edits_main,
            self.edits_subagent,
            self.whole.events,
            self.fragment.events,
            self.blind,
            self.unapplied,
            self.unjudged,
            self.oversize,
            self.unrun,
            self.revivals
        );
        self.whole.print("whole");
        self.fragment.print("fragment (upper bound)");
    }
}

/// The private per-site file, or nothing when `CE_RESIDUE_OUT` is unset.
pub struct Detail(Option<std::fs::File>);

impl Detail {
    pub fn open() -> Self {
        let file = std::env::var_os("CE_RESIDUE_OUT")
            .map(|p| std::fs::File::create(p).expect("CE_RESIDUE_OUT is writable"));
        Self(file)
    }

    /// One line per site: session ordinal, mode, place, kind, bound
    /// name, excerpt, and the session's latest prompt before the edit.
    pub fn sites(&mut self, at: (usize, &str), f: &Findings, j: &Judged, prompt: &str) {
        let Some(out) = self.0.as_mut() else {
            return;
        };
        let flat = |s: &str| s.replace(['\t', '\n', '\r'], " ");
        for r in f.judged_rows(j) {
            let line = format!(
                "{}\t{}\t{}:{}\t{}\t{}\t{}\t{}\n",
                at.0,
                at.1,
                r.file,
                r.line,
                kind_name(r.kind),
                flat(&r.name),
                flat(&r.excerpt),
                flat(prompt)
            );
            out.write_all(line.as_bytes())
                .expect("CE_RESIDUE_OUT write");
        }
    }
}
