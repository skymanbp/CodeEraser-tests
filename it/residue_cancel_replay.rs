//! The cancel family's one measurement (plan v2.36 step 5 part B): kinds
//! 0 `commented` and 4 `shell` read on three corpora, judged by the
//! core's cancel/1 at budget 0 (residue_replay_parts/cancel.rs counts).
//! Three legs, run by hand:
//!
//!   CE_TOMBSTONE_REPO=<checkout> [CE_TOMBSTONE_LIMIT=400] \
//!   CE_CANCEL_SITES_OUT=<list> CE_CANCEL_HUNKS_OUT=<list> CE_CANCEL_REARITY_OUT=<list> \
//!     cargo test --release --test it -- --ignored residue_cancel_public --nocapture
//!   CE_RESIDUE_TRANSCRIPTS=<dir> CE_CANCEL_SITES_OUT=<private list> \
//!   CE_CANCEL_HUNKS_OUT=<private list> CE_CANCEL_FRAGMENT_SITES_OUT=<private list> \
//!   CE_CANCEL_FRAGMENT_HUNKS_OUT=<private list> CE_CANCEL_REARITY_OUT=<private list> \
//!   CE_CANCEL_FRAGMENT_REARITY_OUT=<private list> \
//!     cargo test --release --test it -- --ignored residue_cancel_private --nocapture
//!   CE_RESIDUE_SAMPLE_DIR=<the private sample folder> CE_CANCEL_SAMPLE_OUT=<private list> \
//!     cargo test --release --test it -- --ignored residue_cancel_sample --nocapture
//!
//! A public history: each first-parent commit one changeset, parent
//! blob before, child blob after. The local transcripts: each edit as
//! the PreToolUse leg reads it — a whole edit judged, a fragment edit
//! (both sides fragments) counted apart as an upper bound, a blind or
//! unapplied one counted only. The frozen sample: per stratum, the
//! sampled events with a site of each kind. Stdout carries integers
//! only; site identities, windows and the `rearity` near misses'
//! identities go to the lists the variables name.

use crate::residue_replay::walk_list;
use crate::residue_replay_parts::cancel::{Lists, Pair, Tally, print};
use crate::residue_replay_parts::round::{flush, private_list};
use crate::residue_replay_parts::run::{private, public};
use crate::residue_replay_parts::sample_recall::rows;
use crate::residue_replay_parts::strata::STRATA;
use crate::residue_replay_parts::stream::{Edit, Event, Mode};
use crate::residue_sample_recall::frozen_sample;
use crate::tombstone_replay::loaded_counted;
use codeeraser::cancel::wire;
use codeeraser::corelink::Link;
use codeeraser::scan::lang::Lang;
use serde_json::{Value, json};
use std::io::{BufWriter, Write};
use std::path::Path;

/// One core link offering cancel/1.
pub(crate) fn cancel_link() -> Link {
    codeeraser::corelink::judged::open(&crate::common::core_bin(), wire::CAP)
        .expect("a core offering cancel/1")
}

fn sink(out: &mut Option<BufWriter<std::fs::File>>) -> Option<&mut dyn Write> {
    out.as_mut().map(|w| w as &mut dyn Write)
}

/// One commit through the tally (false: no parent, or git could not
/// pair it).
pub(crate) fn commit(
    root: &Path,
    sha: &str,
    link: &mut Link,
    t: &mut Tally,
    lists: &mut Lists<'_>,
) -> bool {
    let Some((loaded, unread)) = loaded_counted(root, sha) else {
        return false;
    };
    t.pairs[2] += unread;
    let pairs: Vec<Pair> = loaded
        .iter()
        .map(|l| Pair {
            rel: &l.rel,
            lang: l.lang,
            before: &l.before,
            after: &l.after,
        })
        .collect();
    t.changeset(&pairs, link, &json!(sha), lists);
    true
}

#[test]
#[ignore = "git-history instrument: run by hand, see the module header"]
fn residue_cancel_public() {
    let mut p = public("CE_CANCEL_SITES_OUT");
    let [mut hunks, mut rearity] =
        ["CE_CANCEL_HUNKS_OUT", "CE_CANCEL_REARITY_OUT"].map(private_list);
    let (mut link, mut t, mut walked) = (cancel_link(), Tally::default(), 0);
    for sha in &p.shas {
        let mut lists = Lists([sink(&mut p.run.out), sink(&mut hunks), sink(&mut rearity)]);
        walked += usize::from(commit(&p.root, sha, &mut link, &mut t, &mut lists));
    }
    p.run.finish();
    [&mut hunks, &mut rearity].into_iter().for_each(flush);
    let head = match p.shas.first() {
        Some(tip) => format!(
            "commits {} at tip {}, walked {walked}",
            p.shas.len(),
            &tip[..10]
        ),
        None => "no commits".to_owned(),
    };
    print(&head, &t);
}

/// The private leg's counts: a tally for the whole edits, one for the
/// fragment edits, and the edits only counted.
#[derive(Default)]
pub(crate) struct Edits {
    pub whole: Tally,
    pub fragment: Tally,
    /// blind, unapplied, of a language no kind reads
    pub counted: [usize; 3],
}

impl Edits {
    /// One edit as the PreToolUse leg reads it; a whole edit's sites go
    /// to `whole`, a fragment edit's to `fragment`.
    pub(crate) fn edit(
        &mut self,
        e: &Edit,
        link: &mut Link,
        whole: &mut Lists<'_>,
        fragment: &mut Lists<'_>,
    ) {
        let Some(lang) = Lang::judged_path(Path::new(&e.path)) else {
            self.counted[2] += 1;
            return;
        };
        let pair = [Pair {
            rel: &e.path,
            lang,
            before: &e.before,
            after: &e.after,
        }];
        let tag = json!([e.stem, e.id]);
        match e.mode {
            Mode::Whole => self.whole.changeset(&pair, link, &tag, whole),
            Mode::Fragment => self.fragment.changeset(&pair, link, &tag, fragment),
            Mode::Blind => self.counted[0] += 1,
            Mode::Unapplied => self.counted[1] += 1,
        }
    }
}

#[test]
#[ignore = "private-corpus instrument: run by hand, see the module header"]
fn residue_cancel_private() {
    let Some(mut p) = private("residue_cancel_private", "CE_CANCEL_SITES_OUT") else {
        return;
    };
    let [mut hunks, mut rearity] =
        ["CE_CANCEL_HUNKS_OUT", "CE_CANCEL_REARITY_OUT"].map(private_list);
    let mut frag = [
        "CE_CANCEL_FRAGMENT_SITES_OUT",
        "CE_CANCEL_FRAGMENT_HUNKS_OUT",
        "CE_CANCEL_FRAGMENT_REARITY_OUT",
    ]
    .map(private_list);
    let (mut link, mut edits) = (cancel_link(), Edits::default());
    walk_list(&p.list, &mut p.tally, |_, merged, _| {
        while let Some((_, event)) = merged.next_event() {
            if let Event::Edit(e) = event {
                let mut whole = Lists([sink(&mut p.run.out), sink(&mut hunks), sink(&mut rearity)]);
                let mut fragment = Lists(frag.each_mut().map(sink));
                edits.edit(&e, &mut link, &mut whole, &mut fragment);
            }
        }
    });
    p.run.finish();
    [&mut hunks, &mut rearity].into_iter().for_each(flush);
    frag.iter_mut().for_each(flush);
    let [blind, unapplied, other] = edits.counted;
    println!(
        "sessions {}; edits blind {blind}, unapplied {unapplied}, other language {other}",
        p.list.len()
    );
    print("whole edits (judged)", &edits.whole);
    print(
        "fragment edits (both sides fragments, an upper bound)",
        &edits.fragment,
    );
}

/// One stratum's counts: events; whole events with a commented / shell
/// site; fragment events with a commented / shell site; site events
/// labelled `other`; site events marked unsure.
pub(crate) type Stratum = [usize; 7];

/// One sampled event into its stratum's counts.
pub(crate) fn sampled(
    e: &Value,
    truth: &Value,
    link: &mut Link,
    s: &mut Stratum,
    out: &mut Option<&mut dyn Write>,
) {
    s[0] += 1;
    let path = e["path"].as_str().unwrap_or_default();
    let Some(lang) = Lang::judged_path(Path::new(path)) else {
        return;
    };
    let text = |k: &str| e[k].as_str().unwrap_or_default().to_owned();
    let (before, after) = (text("before"), text("after"));
    let mut t = Tally::default();
    let pair = [Pair {
        rel: path,
        lang,
        before: &before,
        after: &after,
    }];
    t.changeset(&pair, link, &e["id"], &mut Lists::default());
    let whole = e["mode"] == "whole";
    let at = if whole { 1 } else { 3 };
    s[at] += usize::from(t.sites[0] > 0);
    s[at + 1] += usize::from(t.sites[1] > 0);
    if t.with_site == 0 {
        return;
    }
    let other = truth["labels"]
        .as_array()
        .is_some_and(|l| l.contains(&json!("other")));
    s[5] += usize::from(other);
    s[6] += usize::from(truth["unsure"].as_bool() == Some(true));
    if let Some(o) = out.as_mut() {
        writeln!(o, "{}", json!([e["id"], e["stratum"], e["mode"], t.sites])).expect("written");
    }
}

#[test]
#[ignore = "private-sample instrument: run by hand, see the module header"]
fn residue_cancel_sample() {
    let Some(dir) = frozen_sample("residue_cancel_sample", &["events", "truth"]) else {
        return;
    };
    let (events, truth) = (
        rows(&dir.join("events.jsonl")),
        rows(&dir.join("truth.jsonl")),
    );
    let mut out = private_list("CE_CANCEL_SAMPLE_OUT");
    let (mut link, mut strata) = (cancel_link(), vec![[0usize; 7]; STRATA.len()]);
    for (e, t) in events.iter().zip(&truth) {
        assert_eq!(e["id"], t["id"], "truth follows the events' order");
        let s = STRATA
            .iter()
            .position(|n| e["stratum"] == *n)
            .expect("a known stratum");
        let mut o = sink(&mut out);
        sampled(e, t, &mut link, &mut strata[s], &mut o);
    }
    flush(&mut out);
    for (name, s) in STRATA.iter().zip(&strata) {
        println!(
            "{name}: events {}, whole with a site commented {} shell {}, fragment with a site commented {} shell {}; site events labelled other {}, unsure {}",
            s[0], s[1], s[2], s[3], s[4], s[5], s[6]
        );
    }
}
