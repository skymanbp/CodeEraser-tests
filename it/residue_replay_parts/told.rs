//! The `told` filter (REVIEW2 §2, REVIEW3 §2): the thing a prompt told
//! to remove or avoid shows up in what was added. From the session's
//! latest prompts before the edit, every instruction-frame word opens a
//! window of the characters after it, in the prompt's ORIGINAL case; the
//! window names only name-like candidates — a quoted span, an ASCII
//! token shaped like an identifier, a run of wide letters — and the edit
//! is admitted when an added comment line, or an added line of a prose
//! path, holds one. A broad candidate filter for the labellers, not a
//! rule.

use super::words as w;

/// Identifier characters of an ASCII token (`::` and `.` included).
fn ident(c: char) -> bool {
    c.is_ascii_alphanumeric() || "_.:-".contains(c)
}

fn wide(c: char) -> bool {
    !c.is_ascii() && c.is_alphabetic()
}

/// Whether `word` sits at `at` in `text` on word boundaries (ASCII
/// words only; a wide word needs none).
fn bounded(text: &str, at: usize, word: &str) -> bool {
    if !word.is_ascii() {
        return true;
    }
    let before = text[..at].chars().next_back();
    let after = text[at + word.len()..].chars().next();
    let edge = |c: Option<char>| c.is_none_or(|c| !(c.is_ascii_alphanumeric() || c == '_'));
    edge(before) && edge(after)
}

/// The windows one prompt opens: up to TOLD_WINDOW characters after
/// each frame word (matched ASCII-case-insensitively), original case.
fn windows_of(p: &str, frames: &[&str]) -> Vec<String> {
    let mut out = Vec::new();
    for (at, _) in p.char_indices() {
        for f in frames {
            let here = p
                .get(at..at + f.len())
                .is_some_and(|s| s.eq_ignore_ascii_case(f));
            if here && bounded(p, at, f) {
                out.push(p[at + f.len()..].chars().take(w::TOLD_WINDOW).collect());
            }
        }
    }
    out
}

/// The spans a window quotes, trimmed, at least two characters.
fn quoted(window: &str) -> Vec<String> {
    let mut out = Vec::new();
    for (open, close) in w::QUOTE_OPEN.iter().zip(w::QUOTE_CLOSE) {
        let mut rest = window;
        while let Some(i) = rest.find(open) {
            let after = &rest[i + open.len()..];
            let Some(j) = after.find(close) else {
                break;
            };
            let span = after[..j].trim();
            if span.chars().count() >= 2 {
                out.push(span.to_string());
            }
            rest = &after[j + close.len()..];
        }
    }
    out
}

/// An ASCII token shaped like an identifier: long enough, and holding
/// `_`, `.`, `::`, a digit, or an upper-case letter after its first.
fn identifier_like(t: &str) -> bool {
    let shaped = t.contains(['_', '.'])
        || t.contains("::")
        || t.chars().any(|c| c.is_ascii_digit())
        || t.chars().skip(1).any(|c| c.is_ascii_uppercase());
    t.len() >= w::TOLD_MIN[0] && shaped
}

/// The candidates one window names.
pub fn candidates(window: &str) -> Vec<String> {
    let tokens = window
        .split(|c: char| !ident(c))
        .map(|t| t.trim_matches(|c| ".:-".contains(c)))
        .filter(|t| identifier_like(t));
    let runs = window
        .split(|c: char| !wide(c))
        .filter(|r| r.chars().count() >= w::TOLD_MIN[1]);
    let mut out = quoted(window);
    out.extend(tokens.chain(runs).map(str::to_string));
    out
}

/// Whether a line holds a candidate: an ASCII one case-insensitively;
/// a wide one whole or, when it is long, any TOLD_MIN[2]-character
/// window of it.
fn holds(line: &str, cand: &str) -> bool {
    if cand.is_ascii() {
        return line.to_lowercase().contains(&cand.to_lowercase());
    }
    let chars: Vec<char> = cand.chars().collect();
    let n = w::TOLD_MIN[2];
    line.contains(cand)
        || (chars.len() >= n
            && chars
                .windows(n)
                .any(|win| line.contains(&win.iter().collect::<String>())))
}

/// Everything one prompt's windows name — computed once per prompt as
/// the walk reads it, not once per edit.
pub fn prompt_names(p: &str) -> Vec<String> {
    windows_of(p, &w::entries(w::TOLD))
        .iter()
        .flat_map(|x| candidates(x))
        .collect()
}

/// The filter: some added comment or prose line holds something the
/// session's latest prompts named (`names` = prompt_names of each
/// prompt before the edit, oldest first).
pub fn told<'a>(added: impl Iterator<Item = &'a str>, prose: bool, names: &[Vec<String>]) -> bool {
    let from = names.len().saturating_sub(w::TOLD_PROMPTS);
    let named: Vec<&String> = names[from..].iter().flatten().collect();
    if named.is_empty() {
        return false;
    }
    added
        .filter(|x| prose || super::filters::is_comment(x))
        .any(|x| named.iter().any(|c| holds(x, c)))
}
