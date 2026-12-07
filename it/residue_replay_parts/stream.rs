//! One record (`*.jsonl`) as a stream of prompts and edits, in file
//! order. Records reach hundreds of MB, so the file is read a line at a
//! time and only rows that can matter are parsed.
//!
//! A prompt = a `user` row, not a sidechain, not meta, not a
//! continuation summary (`isCompactSummary`; counted as skipped), whose
//! content is a string or parts with no `tool_result` part (its text
//! parts joined; an image beside them does not unmake it), not starting
//! with `<` (command and hook wrappers). An edit = an assistant
//! `tool_use` named Edit or Write, joined by `tool_use_id` with the
//! first later `tool_result` part that is not an error. Its sides come
//! from that row's `toolUseResult` when it is an object holding
//! `filePath` (the main record's rows); a subagent record's result
//! rows carry no `toolUseResult` (measured on this machine: none of
//! them do), so there the sides come from the call's own `input` — an
//! Edit is a fragment (`old_string` / `new_string`), a Write is blind
//! (no before text). A call no non-error result answers did not run
//! (`unrun`).

use serde_json::Value;
use std::collections::{BTreeMap, VecDeque};
use std::io::BufRead;

/// How an edit's two sides were recovered (residue-track.md §7).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    /// The record carries the whole file before the edit.
    Whole,
    /// Only the replaced fragment: both sides are fragments.
    Fragment,
    /// A whole-file overwrite with no before text: counted, not judged.
    Blind,
    /// A whole edit the hook's own reading could not apply (no match,
    /// or an ambiguous one without replaceAll): counted, not judged.
    Unapplied,
}

pub struct Edit {
    pub mode: Mode,
    pub path: String,
    pub before: String,
    pub after: String,
    /// The call's tool_use id and the stem of the record it is in —
    /// together the event's identity (the sample leg ranks by them).
    pub id: String,
    pub stem: String,
}

pub enum Event {
    Prompt(String),
    /// A row that would read as a prompt but is the harness's
    /// continuation summary: no prompt, only counted.
    Summary,
    Edit(Edit),
}

/// One record read lazily, an event at a time, each with its ordering
/// key: the row's `timestamp`, carried forward so the key never falls
/// (a row with no timestamp, or one earlier than a row before it,
/// keeps the file's order). `pending` (tool_use id → tool and its
/// input) is this file's own: a result joins only a call of the same
/// record.
pub struct Reader {
    lines: std::io::BufReader<std::fs::File>,
    pending: Pending,
    queue: VecDeque<Event>,
    key: String,
    buf: Vec<u8>,
    stem: String,
}

impl Reader {
    /// None when the file cannot be opened.
    pub fn open(path: &std::path::Path) -> Option<Self> {
        Some(Self {
            lines: std::io::BufReader::new(std::fs::File::open(path).ok()?),
            pending: BTreeMap::new(),
            queue: VecDeque::new(),
            key: String::new(),
            buf: Vec::new(),
            stem: path
                .file_stem()
                .map(|s| s.to_string_lossy().into_owned())
                .unwrap_or_default(),
        })
    }

    /// The next event and its ordering key, or None at the end.
    pub fn next_event(&mut self) -> Option<(String, Event)> {
        loop {
            if let Some(mut e) = self.queue.pop_front() {
                if let Event::Edit(edit) = &mut e {
                    edit.stem.clone_from(&self.stem);
                }
                return Some((self.key.clone(), e));
            }
            if !self.fill() {
                return None;
            }
        }
    }

    /// The Edit / Write calls of this record no result row answered.
    pub fn unrun(&self) -> usize {
        self.pending.len()
    }

    /// Read one line; queue its events. False at the end of the file.
    fn fill(&mut self) -> bool {
        self.buf.clear();
        match self.lines.read_until(b'\n', &mut self.buf) {
            Ok(0) | Err(_) => return false,
            Ok(_) => {}
        }
        let line = String::from_utf8_lossy(&self.buf);
        if !line.contains("\"type\":\"user\"") && !line.contains("\"type\":\"tool_use\"") {
            return true;
        }
        let Ok(row) = serde_json::from_str::<Value>(&line) else {
            return true;
        };
        if let Some(t) = row["timestamp"].as_str().filter(|t| *t > self.key.as_str()) {
            self.key = t.to_string();
        }
        let queue = &mut self.queue;
        row_events(&row, &mut self.pending, &mut |e| queue.push_back(e));
        true
    }
}

/// The Edit / Write calls of a record no result has answered yet:
/// tool_use id → (tool name, the call's input).
type Pending = BTreeMap<String, (String, Value)>;

/// The events one parsed row yields.
fn row_events(row: &Value, pending: &mut Pending, on: &mut impl FnMut(Event)) {
    let parts = row["message"]["content"].as_array().into_iter().flatten();
    if row["type"] == "assistant" {
        for p in parts.filter(|p| p["type"] == "tool_use") {
            let name = p["name"].as_str().unwrap_or_default();
            if matches!(name, "Edit" | "Write") {
                let id = p["id"].as_str().unwrap_or_default();
                pending.insert(id.to_string(), (name.to_string(), p["input"].clone()));
            }
        }
        return;
    }
    if row["type"] != "user" {
        return;
    }
    if let Some(e) = prompt(row) {
        on(e);
    }
    let result = &row["toolUseResult"];
    let answered = parts.filter(|p| p["type"] == "tool_result" && p["is_error"] != true);
    for id in answered.filter_map(|p| p["tool_use_id"].as_str()) {
        if let Some((tool, input)) = pending.remove(id) {
            let mut e = if result["filePath"].is_string() {
                edit(&tool, result)
            } else {
                from_input(&tool, &input)
            };
            e.id = id.to_string();
            on(Event::Edit(e));
        }
    }
}

/// A call's sides read off its own input, for a result row that does
/// not carry `toolUseResult` (a subagent record's): an Edit's two
/// fragments, a Write blind — the record holds no text from before it.
fn from_input(tool: &str, input: &Value) -> Edit {
    let path = str_of(input, "file_path");
    match tool {
        "Edit" => Edit {
            mode: Mode::Fragment,
            path,
            before: str_of(input, "old_string"),
            after: str_of(input, "new_string"),
            id: String::new(),
            stem: String::new(),
        },
        _ => Edit {
            mode: Mode::Blind,
            path,
            before: String::new(),
            after: String::new(),
            id: String::new(),
            stem: String::new(),
        },
    }
}

/// A user row's prompt, when it is one; a continuation summary that
/// would otherwise read as one is `Summary` (not a prompt).
fn prompt(row: &Value) -> Option<Event> {
    if row["isSidechain"] == true || row["isMeta"] == true {
        return None;
    }
    let content = &row["message"]["content"];
    let text = match content.as_array() {
        None => content.as_str()?.to_string(),
        Some(parts) => {
            if parts.iter().any(|p| p["type"] == "tool_result") {
                return None;
            }
            let texts: Vec<&str> = parts
                .iter()
                .filter(|p| p["type"] == "text")
                .filter_map(|p| p["text"].as_str())
                .collect();
            texts.join("\n")
        }
    };
    let t = text.trim_start();
    if t.is_empty() || t.starts_with('<') {
        return None;
    }
    Some(if row["isCompactSummary"] == true {
        Event::Summary
    } else {
        Event::Prompt(t.to_string())
    })
}

fn str_of(v: &Value, key: &str) -> String {
    v[key].as_str().unwrap_or_default().to_string()
}

/// One answered call's sides, by the result fields this machine's
/// records carry: Edit → oldString / newString / originalFile /
/// replaceAll; Write → content / originalFile / type.
fn edit(tool: &str, r: &Value) -> Edit {
    let path = str_of(r, "filePath");
    let original = r["originalFile"].as_str();
    let (mode, before, after) = match (tool, original) {
        ("Write", _) if r["type"] == "create" => (Mode::Whole, String::new(), str_of(r, "content")),
        ("Write", Some(o)) => (Mode::Whole, o.to_string(), str_of(r, "content")),
        ("Write", None) => (Mode::Blind, String::new(), String::new()),
        (_, None) => (
            Mode::Fragment,
            str_of(r, "oldString"),
            str_of(r, "newString"),
        ),
        (_, Some(o)) => match applied(o, r) {
            Some(after) => (Mode::Whole, o.to_string(), after),
            None => (Mode::Unapplied, String::new(), String::new()),
        },
    };
    Edit {
        mode,
        path,
        before,
        after,
        id: String::new(),
        stem: String::new(),
    }
}

/// The edit applied to the file before it, the way the PreToolUse
/// hook applies it (guard/applied.rs `apply`): CRLF folded to LF on
/// all three strings, an empty or unmatched old string or an ambiguous
/// match without replaceAll is no applied text.
fn applied(original: &str, r: &Value) -> Option<String> {
    let on_disk = original.replace("\r\n", "\n");
    let old = str_of(r, "oldString").replace("\r\n", "\n");
    let new = str_of(r, "newString").replace("\r\n", "\n");
    if old.is_empty() {
        return None;
    }
    match (r["replaceAll"] == true, on_disk.matches(&old).count()) {
        (_, 0) | (false, 2..) => None,
        (false, _) => Some(on_disk.replacen(&old, &new, 1)),
        (true, _) => Some(on_disk.replace(&old, &new)),
    }
}
