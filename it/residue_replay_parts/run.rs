//! What every hand-run replay leg opens: one core link offering the
//! tombstone family and the private list a variable names, over either
//! the local transcripts (the sample leg's session list and filters) or
//! a git history (it/tombstone_replay.rs `history`).

use super::round::{flush, private_list};
use super::tally::Tally;
use crate::residue_replay::{listed, transcripts};
use crate::tombstone_replay::{history, tombstone_link};
use codeeraser::corelink::Link;
use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::PathBuf;

/// The link and the private list.
pub struct Run {
    pub link: Link,
    pub out: Option<BufWriter<File>>,
}

impl Run {
    pub fn open(var: &str) -> Run {
        Run {
            link: tombstone_link(),
            out: private_list(var),
        }
    }

    /// The private list as a writer, when one is named.
    pub fn sink(out: &mut Option<BufWriter<File>>) -> Option<&mut dyn Write> {
        out.as_mut().map(|w| w as &mut dyn Write)
    }

    pub fn finish(mut self) {
        flush(&mut self.out);
    }
}

/// A run over the local transcripts: the session list and the tally
/// that counted the skipped sessions.
pub struct Private {
    pub run: Run,
    pub tally: Tally,
    pub list: Vec<(usize, PathBuf)>,
}

/// The transcripts run of leg `leg` writing to `var`, or None with the
/// leg's named skip printed.
pub fn private(leg: &str, var: &str) -> Option<Private> {
    let root = transcripts(leg)?;
    let (tally, list) = listed(&root);
    Some(Private {
        run: Run::open(var),
        tally,
        list,
    })
}

/// A run over a git history: its checkout and commits, newest first.
pub struct Public {
    pub run: Run,
    pub root: PathBuf,
    pub shas: Vec<String>,
}

pub fn public(var: &str) -> Public {
    let (root, shas) = history();
    Public {
        run: Run::open(var),
        root,
        shas,
    }
}
