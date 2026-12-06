//! One session's records as ONE event stream: the top-level record and
//! every subagent record under `<record stem>/subagents/`, merged by the
//! timestamp of the row that produced each event (the prompt row, or the
//! result row of an edit).
//!
//! STREAMING: one `stream::Reader` per file, each holding at most the
//! events of the row it last read, and a k-way merge over their heads —
//! memory is bounded by the number of files, not by the session's size.
//! A file's keys never fall (stream.rs carries the timestamp forward), so
//! each file's own order is kept; on equal keys the lower file index
//! wins, and index 0 is the top-level record — main before subagent.

use super::stream::{Event, Reader};
use std::path::{Path, PathBuf};

/// The `*.jsonl` files directly inside `dir` (none when it is absent).
pub fn records_in(dir: &Path) -> Vec<PathBuf> {
    std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| p.is_file() && p.extension().is_some_and(|x| x == "jsonl"))
        .collect()
}

/// The subagent records of a top-level record, by file name.
pub fn subagent_records(record: &Path) -> Vec<PathBuf> {
    let Some(stem) = record.file_stem() else {
        return Vec::new();
    };
    let mut out = records_in(&record.with_file_name(stem).join("subagents"));
    out.sort();
    out
}

/// The merge: every reader and the event it holds next.
pub struct Merged {
    readers: Vec<Reader>,
    heads: Vec<Option<(String, Event)>>,
}

impl Merged {
    /// Readers in file-index order: the top-level record first.
    pub fn new(mut readers: Vec<Reader>) -> Self {
        let heads = readers.iter_mut().map(Reader::next_event).collect();
        Self { readers, heads }
    }

    /// The next event of the session and the index of its file.
    pub fn next_event(&mut self) -> Option<(usize, Event)> {
        let key = |i: usize| self.heads[i].as_ref().map(|(k, _)| k.as_str());
        let i = (0..self.heads.len())
            .filter(|&i| self.heads[i].is_some())
            .min_by(|&a, &b| key(a).cmp(&key(b)).then(a.cmp(&b)))?;
        let (_, event) = self.heads[i].take()?;
        self.heads[i] = self.readers[i].next_event();
        Some((i, event))
    }

    /// The calls no result row answered, over every file of the session.
    pub fn unrun(&self) -> usize {
        self.readers.iter().map(Reader::unrun).sum()
    }
}
