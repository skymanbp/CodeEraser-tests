//! Evidence cells and mark candidates (first run in plan v2.36 step 4):
//! the (marks, negs) cells of the prose rows that bind a known name, at
//! three negation reaches, and the candidate marks and the comment-leader
//! split as counterfactuals (residue_replay_parts/evidence_cells.rs,
//! negation_reach.rs, mark_candidates.rs). Two corpora kinds, run by hand:
//!
//!   CE_TOMBSTONE_REPO=<checkout> [CE_TOMBSTONE_LIMIT=400] \
//!   CE_TOMBSTONE_MARKS_OUT=<private list> CE_TOMBSTONE_NEGS_OUT=<private list> \
//!   CE_TOMBSTONE_LEADER_OUT=<private list> \
//!     cargo test --release --test it -- --ignored residue_evidence_cells_public --nocapture
//!   CE_RESIDUE_TRANSCRIPTS=<dir> CE_RESIDUE_MARKS_OUT=<private list> \
//!   CE_RESIDUE_NEGS_OUT=<private list> CE_RESIDUE_SITES_OUT=<private list> \
//!   CE_RESIDUE_LEADER_OUT=<private list> \
//!     cargo test --release --test it -- --ignored residue_evidence_cells_private --nocapture
//!
//! A public history is measured as the tombstone FPR replay measures it
//! (each commit one changeset, no session, no instruction); the local
//! transcripts' judged edits as the round of step 3 measures them (the
//! session union and the shipped instruction binding). Every judgment
//! is the core's at budget 0. Stdout carries integers and vocabulary
//! entries only; the sentences go to the private lists.

use crate::residue_filters::record;
use crate::residue_replay::walk_list;
use crate::residue_replay_parts::evidence_cells::{Lists, Measured, RowScan, print};
use crate::residue_replay_parts::negation_reach;
use crate::residue_replay_parts::round::{Counts, Walk, flush, judge, private_list};
use crate::residue_replay_parts::run::{Run, private, public};
use crate::residue_round_controls::{said, written};
use crate::tombstone_replay::{loaded, text_of, tombstone_link};
use codeeraser::scan::lang::Lang;
use codeeraser::tombstone::instruct::Binding;
use codeeraser::tombstone::surfaces::{added, prose};
use codeeraser::tombstone::{self, PairText, Policy, Session};

#[test]
#[ignore = "git-history instrument: run by hand, see the module header"]
fn residue_evidence_cells_public() {
    let mut p = public("CE_TOMBSTONE_MARKS_OUT");
    let mut negs_out = private_list("CE_TOMBSTONE_NEGS_OUT");
    let mut leader_out = private_list("CE_TOMBSTONE_LEADER_OUT");
    let mut scan = RowScan::default();
    for sha in &p.shas {
        let Some(loaded) = loaded(&p.root, sha) else {
            continue;
        };
        let pairs: Vec<PairText> = loaded.iter().map(text_of).collect();
        let none = (Session::default(), Binding::default());
        let f = tombstone::measure(&pairs, &none.0, &none.1, &Policy::default());
        let j = judge(&mut p.run.link, &f);
        let m = Measured {
            pairs: &pairs,
            session: &none.0,
            findings: &f,
            judged: &j,
            tag: sha,
        };
        let mut lists = Lists {
            marks: Run::sink(&mut p.run.out),
            leader: Run::sink(&mut leader_out),
            negs: Run::sink(&mut negs_out),
            sites: None,
        };
        scan.add(&m, &mut lists);
    }
    p.run.finish();
    flush(&mut negs_out);
    flush(&mut leader_out);
    let tip = p.shas.first().map_or("-", |s| &s[..10]);
    print(&format!("commits {} at tip {tip}", p.shas.len()), &scan);
    negation_reach::print(&scan.near, false);
}

#[test]
#[ignore = "private-corpus instrument: run by hand, see the module header"]
fn residue_evidence_cells_private() {
    let Some(mut p) = private("residue_evidence_cells_private", "CE_RESIDUE_MARKS_OUT") else {
        return;
    };
    let (mut counts, mut scan) = (Counts::default(), RowScan::default());
    scan.places = true;
    let mut negs_out = private_list("CE_RESIDUE_NEGS_OUT");
    let mut sites_out = private_list("CE_RESIDUE_SITES_OUT");
    let mut leader_out = private_list("CE_RESIDUE_LEADER_OUT");
    walk_list(&p.list, &mut p.tally, |_, merged, _| {
        let mut walk = Walk::new(&mut p.run.link, &mut counts, None);
        walk.extra.scan = Some(&mut scan);
        walk.extra.lists = Lists {
            marks: Run::sink(&mut p.run.out),
            leader: Run::sink(&mut leader_out),
            negs: Run::sink(&mut negs_out),
            sites: Run::sink(&mut sites_out),
        };
        walk.drain(|| merged.next_event().map(|(_, e)| e));
    });
    p.run.finish();
    flush(&mut negs_out);
    flush(&mut sites_out);
    flush(&mut leader_out);
    print(&format!("sessions {}, judged edits", p.list.len()), &scan);
    negation_reach::print(&scan.near, true);
}

/// The three sentences of the controls: a candidate mark, a negation, a
/// mark of today's vocabulary — each binding the erased `old_helper`.
/// `removed` is a mark AND a negation (the broad table), so the third
/// row lands in the cell (>=1, >=1).
/// The first two share a line: a row is told apart by its excerpt.
const BEFORE: &str = "pub fn old_helper() {}\npub fn keep() {}\n";
const AFTER: &str = "pub fn keep() {}\n// old_helper is deprecated. old_helper is not used.\n// old_helper was removed.\n";

/// The scan's integers: rows, cells, the `deprecated` adds, today's
/// sites, negation entries counted, mismatches.
fn read(s: &RowScan) -> (usize, [[usize; 2]; 2], usize, usize, usize, usize) {
    let entries = s.neg_entries.values().sum();
    let deprecated = s.candidates.adds[2];
    (
        s.rows,
        s.cells,
        deprecated,
        s.sites,
        entries,
        s.neg_mismatch,
    )
}

const WANT: (usize, [[usize; 2]; 2], usize, usize, usize, usize) =
    (3, [[1, 1], [0, 1]], 1, 1, 1, 0);

/// A control changeset (BEFORE to `after`), commit-shaped, through a
/// scan (`places`: count the sites by where their files live).
fn scanned(after: &str, places: bool) -> RowScan {
    let pairs = [PairText {
        rel: "src/lib.rs",
        before: BEFORE,
        after,
        lang: Lang::Rust,
    }];
    let session = Session::default();
    let f = tombstone::measure(&pairs, &session, &Binding::default(), &Policy::default());
    let j = judge(&mut tombstone_link(), &f);
    let mut scan = RowScan {
        places,
        ..RowScan::default()
    };
    let m = Measured {
        pairs: &pairs,
        session: &session,
        findings: &f,
        judged: &j,
        tag: "control",
    };
    scan.add(&m, &mut Lists::default());
    scan
}

/// One commit-shaped changeset through the scan, as the public leg reads it.
#[test]
fn the_row_scan_counts_cells_candidates_and_negations() {
    assert_eq!(read(&scanned(AFTER, false)), WANT);
}

/// The same changeset as a session's Write, through the round's walk.
#[test]
fn the_round_walk_hands_its_judged_edits_to_the_scan() {
    let rows = [
        vec![said("go on")],
        written("src/lib.rs", Some(BEFORE), AFTER).to_vec(),
    ]
    .concat();
    let text: String = rows.iter().map(|r| format!("{r}\n")).collect();
    let mut reader = record("evidence-cells-control", &text);
    let (mut link, mut counts, mut scan) =
        (tombstone_link(), Counts::default(), RowScan::default());
    let mut walk = Walk::new(&mut link, &mut counts, None);
    walk.extra.scan = Some(&mut scan);
    walk.drain(|| reader.next_event().map(|(_, e)| e));
    assert_eq!(read(&scan), WANT);
}

/// The reach cells and the places over the control's three rows, each
/// binding two names
/// (`old_helper` and `helper`: the erased identifier's window that is a
/// suffix of it passes the floors as a name of its own); at reach 0 no
/// row is negated; at the table's reach and unlimited,
/// `old_helper is not used.` and `old_helper was removed.` are (their
/// negation two words from the name); the one (marks 0, negs >= 1) row
/// has an erased source; the one site is placed; the five more
/// candidates add nothing here.
#[test]
fn the_near_cells_count_each_reach_and_place_every_site() {
    let scan = scanned(AFTER, true);
    let n = &scan.near;
    let cells = [[[2, 0], [1, 0]], [[1, 1], [0, 1]], [[1, 1], [0, 1]]];
    assert_eq!(n.cells, cells);
    let counts = (n.multi, n.disagree, n.negated, n.erased_or_session);
    assert_eq!(counts, ([1, 2], 0, 1, 1));
    assert_eq!(n.places.iter().sum::<usize>(), scan.sites);
    assert_eq!(scan.candidates.adds[9..], [0; 5], "the five more");
}

/// A mark split over comment lines, on a synthetic block: `used to`
/// runs over two `///` lines and, the leaders out of the sentence since
/// plan v2.36 step 4, the row's sentence carries it; dropping leaders in
/// the instrument adds nothing (the leader column reads 0: the product's
/// reading and the leader-stripped one agree).
#[test]
fn a_mark_split_over_comment_lines_is_read_as_one_mark() {
    let split = "pub fn keep() {}\n/// old_helper was used\n/// to read the rows.\n";
    let p = PairText {
        rel: "src/lib.rs",
        before: BEFORE,
        after: split,
        lang: Lang::Rust,
    };
    let texts: Vec<String> = prose(&p, &added(&p).lines)
        .into_iter()
        .map(|s| s.text)
        .collect();
    assert!(texts.iter().any(|t| t.contains("used to")), "{texts:?}");
    let scan = scanned(split, false);
    assert_eq!((scan.rows, scan.cells[0][0] + scan.cells[0][1]), (1, 0));
    assert_eq!(scan.candidates.leader, 0, "the product reads the mark");
    assert_eq!(
        scanned(AFTER, false).candidates.leader,
        0,
        "no leader inside"
    );
}

/// Each place a site's file can be in, under a fixture root the ascent
/// stops at: a work tree with a ce.toml, one without, no work tree, gone.
#[test]
fn a_site_is_placed_by_its_work_tree() {
    let root = crate::common::tmp("negation-reach-places");
    let files = ["a/x/f.md", "b/f.md", "c/f.md"];
    for d in ["a/.git", "b/.git", "a/x", "c"] {
        std::fs::create_dir_all(root.join(d)).expect("mkdir");
    }
    std::fs::write(root.join("a/ce.toml"), "").expect("ce.toml");
    for f in files {
        std::fs::write(root.join(f), "x").expect("file");
    }
    let got: Vec<usize> = files
        .iter()
        .chain(&["gone.md"])
        .map(|f| negation_reach::place(&root.join(f), Some(&root)))
        .collect();
    assert_eq!(got, [0, 1, 2, 3]);
}

/// The write-before reading of the shipped rule's 43 transcript sites
/// (docs/FPR-TOMBSTONE.md): 15 false and 37 strict of 16,356 events, with
/// the exact two-sided 95 % bounds (percent, three decimals).
#[test]
fn the_transcript_rates_carry_their_exact_bounds() {
    let bounds = [15, 37].map(|k| {
        let (lo, hi) = crate::common::stats::clopper_pearson(16_356, k);
        println!("{k} / 16356: {:.3} % to {:.3} %", lo, hi);
        (
            crate::common::stats::round3(lo),
            crate::common::stats::round3(hi),
        )
    });
    assert_eq!(bounds, [(0.051, 0.151), (0.159, 0.312)]);
}
