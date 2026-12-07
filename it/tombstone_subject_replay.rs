//! The commit-title route of the instruction source over a git history
//! (plan v2.36 step 3, first replay round): every first-parent commit
//! read the way `ce commitmsg` reads its message — the subject line (the
//! first non-blank line) as an instruction whose plain phrases may name
//! only what the commit erased (no index: a history has none), bound for
//! that commit; the staged pairs and the whole message as one more
//! surface measured and judged with budget 0 over one core link. The
//! commits walked are it/tombstone_replay.rs's (CE_TOMBSTONE_REPO,
//! CE_TOMBSTONE_LIMIT as there). Run by hand:
//!
//!   CE_TOMBSTONE_REPO=<checkout> CE_TOMBSTONE_ROUND_OUT=<private file> \
//!     cargo test --release --test it -- --ignored tombstone_subject_replay --nocapture
//!
//! Stdout carries integers only. CE_TOMBSTONE_ROUND_OUT = a file
//! outside the repository receiving one line per instructed site
//! (commit, place, row integers) and per message row the rule kept out.
//!
//! "Kept out": the message is no site of its own subject — its face
//! binds the erased source only. The counterfactual measures the message
//! with the subject's names as session keys and relabels that source as
//! the subject's instructed bits (the first bound name's, or every kind
//! the subject gave when that name was no instructed one), then asks the
//! core again: the message rows it would judge instructed sites.

use crate::residue_replay_parts::round::{Instructed, flush, judge, private_list};
use crate::residue_round_replay::print_sites;
use crate::tombstone_replay::{history, loaded, text_of, tombstone_link};
use codeeraser::corelink::Link;
use codeeraser::scan::lang::Lang;
use codeeraser::tombstone::instruct::{Binding, Declared, read};
use codeeraser::tombstone::{self, Findings, PairText, Policy, Session, names, wire};
use std::collections::BTreeSet;
use std::io::Write;
use std::path::Path;

/// The message surface's name (audit::tombstone::MESSAGE).
const MESSAGE: &str = "COMMIT_EDITMSG";

/// What a subject's plain phrase may name: the commit's erased keys.
struct ErasedOnly<'a>(&'a BTreeSet<u64>);

impl Declared for ErasedOnly<'_> {
    fn declares(&self, key: u64) -> bool {
        self.0.contains(&key)
    }
    fn any(&self) -> bool {
        !self.0.is_empty()
    }
}

/// What the route counts; `erased_sites` = the sites the erased or
/// session source made (the core's sites minus its instructed table).
#[derive(Default)]
pub(crate) struct Counts {
    pub(crate) read: usize,
    pub(crate) framed: usize,
    pub(crate) names: usize,
    pub(crate) sites: Instructed,
    pub(crate) erased_sites: usize,
    pub(crate) with_site: usize,
    pub(crate) kept_out: usize,
}

#[test]
#[ignore = "git-history instrument: run by hand, see the module header"]
fn tombstone_subject_replay() {
    let (root, shas) = history();
    let mut out = private_list("CE_TOMBSTONE_ROUND_OUT");
    let mut link = tombstone_link();
    let mut c = Counts::default();
    for sha in &shas {
        let sink = out.as_mut().map(|w| w as &mut dyn Write);
        commit(&root, sha, &mut link, &mut c, sink);
    }
    flush(&mut out);
    println!(
        "commit-title route: subject read with Declared = the commit's erased keys, no index; message = the whole message; budget 0"
    );
    println!(
        "commits {} at tip {}; read (with a parent) {}; subjects with a frame {}; names bound {}",
        shas.len(),
        shas.first().map_or("-", |s| &s[..10]),
        c.read,
        c.framed,
        c.names
    );
    print_sites("instructed sites", &c.sites);
    println!(
        "commits with at least one instructed site {}; erased or session sites {}; message-face rows kept out by the message rule {}",
        c.with_site, c.erased_sites, c.kept_out
    );
}

/// One commit through the route.
pub(crate) fn commit(
    root: &Path,
    sha: &str,
    link: &mut Link,
    c: &mut Counts,
    out: Option<&mut dyn Write>,
) {
    let Some(loaded) = loaded(root, sha) else {
        return;
    };
    let pairs: Vec<PairText> = loaded.iter().map(text_of).collect();
    let msg = crate::common::git_out(root, &["log", "-1", "--format=%B", sha]).1;
    let policy = Policy::default();
    let erased = tombstone::erased_keys(&pairs, &policy);
    let subject = msg.lines().find(|l| !l.trim().is_empty()).unwrap_or("");
    let r = read(subject, &policy, &ErasedOnly(&erased));
    c.read += 1;
    c.framed += usize::from(r.frames > 0);
    c.names += r.names.len();
    let b = Binding::of_reading(&r);
    let face = [PairText {
        rel: MESSAGE,
        before: "",
        after: &msg,
        lang: Lang::Markdown,
    }];
    let f = tombstone::measure_with(&pairs, &face, &Session::default(), &b, &policy);
    let j = judge(link, &f);
    c.sites.add(&f, &j);
    c.erased_sites += j.sites.len() - j.instructed.len();
    c.with_site += usize::from(!j.instructed.is_empty());
    let kept = kept_out(link, &pairs, &face, &b);
    c.kept_out += kept.len();
    if let Some(out) = out {
        for r in j.instructed.iter().filter_map(|&i| f.rows.get(i)) {
            writeln!(out, "{sha}\tsite\t{}\t{}", r.place(), r.source).expect("written");
        }
        for line in kept {
            writeln!(out, "{sha}\tkept-out\t{MESSAGE}:{line}").expect("written");
        }
    }
}

/// The message rows the rule kept out (their lines): the counterfactual
/// of the module header.
fn kept_out(link: &mut Link, pairs: &[PairText], face: &[PairText], b: &Binding) -> Vec<usize> {
    if b.is_empty() {
        return Vec::new();
    }
    let session = Session {
        keys: b.remove.union(&b.avoid).copied().collect(),
        wide: b.wide.clone(),
    };
    let none = Binding::default();
    let cf = tombstone::measure_with(pairs, face, &session, &none, &Policy::default());
    let rows: Vec<usize> = (0..cf.rows.len())
        .filter(|&i| cf.rows[i].file == MESSAGE && cf.rows[i].source & 2 != 0)
        .collect();
    if rows.is_empty() {
        return Vec::new();
    }
    let all = wire::rows(&cf);
    let wire_rows: Vec<wire::WireRow> = rows.iter().map(|&i| relabel(&cf, &all, i, b)).collect();
    let reply = wire::ask(link, &wire_rows, Some(0)).unwrap_or_else(|why| panic!("{why}"));
    let j = wire::consume(&reply, wire_rows.len()).unwrap_or_else(|why| panic!("{why}"));
    j.instructed
        .iter()
        .map(|&i| cf.rows[rows[i]].line)
        .collect()
}

/// One counterfactual row with the session bit replaced by the
/// instructed bits.
fn relabel(cf: &Findings, all: &[wire::WireRow], i: usize, b: &Binding) -> wire::WireRow {
    let mut row = all[i];
    let first = b.source(names::key(&cf.rows[i].name));
    let every =
        (if b.remove.is_empty() { 0 } else { 4 }) | (if b.avoid.is_empty() { 0 } else { 8 });
    let instructed = if first != 0 { first } else { every };
    row[4] = (row[4] & !2) | u64::from(instructed);
    row
}
