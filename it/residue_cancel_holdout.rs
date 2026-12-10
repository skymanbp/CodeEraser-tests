//! The cancel family's holdout reading (plan v2.36 step 6, section 8
//! of the lane brief): kinds 0-4 read once on corpora no cancel
//! definition was written from, through the public leg's own walk
//! (it/residue_cancel_replay.rs `walk`). The windows are the ledgers'
//! own, read by their own readers, never a second history reader:
//! - a language-ledger corpus (contracts/eval/fpr-lang-v1.json: lua,
//!   fmt, gson, luarocks, stringr) at its exam tip
//!   (eval_lang_parts::exam_of_corpus), over the newest WINDOW
//!   first-parent commits (common::history::chain_of), as
//!   it/fpr_lang_replay.rs reads it;
//! - the change-set ledger's ripgrep slice at its pinned tip
//!   (eval_support::PINNED_CORPORA), the commits of its frozen slice
//!   (l2_fpr_replay_parts::ground_truth), as it/l2_fpr_replay.rs reads
//!   it.
//!
//! With CE_CANCEL_SLICE=n the window is the n-th slice (sections 9 and
//! 10, J5 and K5): the WINDOW first-parent commits just before the
//! oldest commit of slice n-1 — that slice's base and the 399 before
//! it, or all of the earlier history where it is shorter — read by the
//! same chain_of.
//!
//! Run by hand:
//!
//!   CE_CANCEL_HOLDOUT=<corpus> CE_CANCEL_CLONE_ROOT=<clones> [CE_CANCEL_SLICE=<n>] \
//!   CE_CANCEL_SITES_OUT=<list> CE_CANCEL_HUNKS_OUT=<list> CE_CANCEL_REARITY_OUT=<list> \
//!     cargo test --release --test it -- --ignored residue_cancel_holdout --nocapture

use crate::common::ledger::WINDOW;
use crate::common::{chain_of, first_parent};
use crate::eval_lang_parts::exam_of_corpus;
use crate::eval_support::{PINNED_CORPORA, pinned_at};
use crate::residue_cancel_replay::walk;
use crate::residue_replay_parts::run::{Public, Run};
use std::path::{Path, PathBuf};

/// The holdout corpus's checkout, its tip and its window's commits.
fn window(base: &Path, name: &str) -> (PathBuf, String, Vec<String>) {
    if let Some((_, tip)) = PINNED_CORPORA.iter().find(|(n, _)| *n == name) {
        let root = pinned_at(base, name, tip);
        let (slice, labels) = crate::l2_fpr_replay::docs_of(name);
        let gt = crate::l2_fpr_replay_parts::ground_truth(&root, &slice, &labels);
        return (
            root,
            tip.to_string(),
            gt.into_iter().map(|(s, _)| s).collect(),
        );
    }
    let (_, tip) = exam_of_corpus(name);
    let root = pinned_at(base, name, tip);
    let mut shas = chain_of(&root, tip, Some(WINDOW));
    shas.remove(0); // the window's base: its parent is outside the window
    shas.reverse();
    (root, tip.to_string(), shas)
}

/// The second slice: the WINDOW first-parent commits ending at the
/// parent of the first slice's oldest commit, newest first.
fn before(root: &Path, tip: &str, slice: &[String]) -> Vec<String> {
    let line = first_parent(root, tip);
    let oldest = line
        .iter()
        .rposition(|c| slice.contains(c))
        .expect("the first slice lies on the tip's first-parent line");
    let start = line
        .get(oldest + 1)
        .expect("history before the first slice");
    let mut shas = chain_of(root, start, Some(WINDOW));
    if shas.len() > WINDOW {
        shas.remove(0); // the window's base: its parent is outside the window
    }
    shas.reverse();
    shas
}

/// The corpus's checkout, its tip and the commits of its `slice`-th
/// slice (1 = the ledger's own window).
pub(crate) fn slice_of(base: &Path, name: &str, slice: usize) -> (PathBuf, String, Vec<String>) {
    let (root, tip, mut shas) = window(base, name);
    for _ in 1..slice {
        shas = before(&root, &tip, &shas);
    }
    (root, tip, shas)
}

/// What a run by hand asks for: the corpus (CE_CANCEL_HOLDOUT), the
/// clones' folder (CE_CANCEL_CLONE_ROOT) and the slice
/// (CE_CANCEL_SLICE, 1 when unset).
fn asked() -> (String, PathBuf, usize) {
    let name = std::env::var("CE_CANCEL_HOLDOUT").expect("CE_CANCEL_HOLDOUT names the corpus");
    let base = std::env::var_os("CE_CANCEL_CLONE_ROOT")
        .map(PathBuf::from)
        .expect("CE_CANCEL_CLONE_ROOT names the clones' folder");
    let slice = std::env::var("CE_CANCEL_SLICE").map_or(1, |s| s.parse().expect("a slice number"));
    (name, base, slice)
}

/// The slices' windows alone, before any is read (the pre-registration
/// of a further slice): for CE_CANCEL_HOLDOUT, slices 1 to
/// CE_CANCEL_SLICE, each one line - newest, oldest, commits - read by
/// the same `window` and `before` the reading uses, no commit walked; a
/// slice with no history before it says so and ends the list.
#[test]
#[ignore = "holdout instrument: run by hand, see the module header"]
fn residue_cancel_window() {
    let (name, base, last) = asked();
    let (root, tip, mut shas) = window(&base, &name);
    for n in 1..=last {
        if n > 1 {
            let earlier = std::panic::catch_unwind(|| before(&root, &tip, &shas));
            let Ok(next) = earlier else {
                println!("window {name} slice {n}: no history before slice {}", n - 1);
                return;
            };
            shas = next;
        }
        let (newest, oldest) = (
            shas.first().expect("a commit"),
            shas.last().expect("a commit"),
        );
        println!(
            "window {name} slice {n}: newest {newest} oldest {oldest} commits {}",
            shas.len()
        );
    }
}

#[test]
#[ignore = "holdout instrument: run by hand, see the module header"]
fn residue_cancel_holdout() {
    let (name, base, slice) = asked();
    let (root, tip, shas) = slice_of(&base, &name, slice);
    let p = Public {
        run: Run::open("CE_CANCEL_SITES_OUT"),
        root,
        shas,
    };
    walk(p, &tip);
}
