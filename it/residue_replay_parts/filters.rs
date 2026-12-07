//! The sample leg's candidate filters (BRIEF2 "Deterministic choice"):
//! broad, high-recall readings of one edit that decide which events the
//! labellers look at. They are not rules and judge nothing. Word lists
//! live in words.rs.

use super::words as w;
use std::collections::BTreeMap;

/// The filters, by bit, in stratum order after `random`.
pub const FILTERS: [&str; 7] = [
    "neg",
    "told",
    "commented",
    "shell",
    "switched",
    "overridden",
    "inverse",
];

/// One edit's lines: the trimmed after lines, which of them the before
/// side does not hold (a multiset difference), and the trimmed before
/// lines the after side does not hold.
pub struct Lines<'a> {
    pub after: Vec<&'a str>,
    pub added: Vec<usize>,
    pub removed: Vec<&'a str>,
    pub before: Vec<&'a str>,
}

impl<'a> Lines<'a> {
    pub fn of(before: &'a str, after: &'a str) -> Self {
        let before: Vec<&str> = before.lines().map(str::trim).collect();
        let after: Vec<&str> = after.lines().map(str::trim).collect();
        let mut left: BTreeMap<&str, usize> = BTreeMap::new();
        for l in &before {
            *left.entry(l).or_default() += 1;
        }
        let mut added = Vec::new();
        for (i, l) in after.iter().enumerate() {
            match left.get_mut(l) {
                Some(n) if *n > 0 => *n -= 1,
                _ => added.push(i),
            }
        }
        let removed = left
            .into_iter()
            .flat_map(|(l, n)| std::iter::repeat_n(l, n))
            .collect();
        Self {
            after,
            added,
            removed,
            before,
        }
    }

    fn added(&self) -> impl Iterator<Item = &'a str> + '_ {
        self.added.iter().map(|&i| self.after[i])
    }
}

fn holds(text: &str, words: &[&str]) -> bool {
    let low = text.to_lowercase();
    words.iter().any(|x| low.contains(&x.to_lowercase()))
}

pub fn is_comment(line: &str) -> bool {
    w::COMMENT_LEADERS.iter().any(|l| line.starts_with(l))
}

/// An added comment line — or any added line of a prose path — holding
/// a negation, absence or retrospective word.
pub fn neg(l: &Lines, prose: bool) -> bool {
    let words = w::entries(w::NEG);
    l.added()
        .any(|x| (prose || is_comment(x)) && holds(x, &words))
}

/// Something a prompt told to remove or avoid shows up in an added
/// comment or prose line (told.rs).
pub fn told(l: &Lines, prose: bool, names: &[Vec<String>]) -> bool {
    super::told::told(l.added(), prose, names)
}

/// Whitespace folded to single spaces.
fn folded(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// A comment line's body: leader and closer stripped, whitespace folded.
fn body(line: &str) -> String {
    let leader = w::COMMENT_LEADERS.iter().find(|p| line.starts_with(**p));
    let mut rest = &line[leader.map_or(0, |p| p.len())..];
    for c in w::COMMENT_CLOSERS {
        rest = rest.trim_end().strip_suffix(c).unwrap_or(rest);
    }
    folded(rest)
}

/// A comment body that looks like code: it ends like a statement or a
/// block, holds ` = `, or holds `(` followed later by `)`.
fn looks_like_code(b: &str) -> bool {
    let call = b.find('(').is_some_and(|i| b[i..].contains(')'));
    b.ends_with(w::CODE_ENDS) || b.contains(" = ") || call
}

/// The two arms of `commented`: exact — an added comment line whose
/// body (at least three tokens) is a removed code line; broad — an
/// added comment line whose body (at least three tokens) looks like
/// code, in an edit that removes a code line.
pub fn commented_arms(l: &Lines) -> [bool; 2] {
    let code: Vec<String> = l
        .removed
        .iter()
        .filter(|x| !is_comment(x))
        .map(|x| folded(x))
        .collect();
    let bodies: Vec<String> = l
        .added()
        .filter(|x| is_comment(x))
        .map(body)
        .filter(|b| b.split(' ').count() >= 3)
        .collect();
    let exact = bodies.iter().any(|b| code.contains(b));
    let broad = !code.is_empty() && bodies.iter().any(|b| looks_like_code(b));
    [exact, broad]
}

pub fn commented(l: &Lines) -> bool {
    commented_arms(l).contains(&true)
}

/// An added line that is only a stub body.
pub fn shell(l: &Lines) -> bool {
    let stubs = w::entries(w::STUBS);
    l.added().any(|x| {
        let bare = x.strip_suffix(';').unwrap_or(x);
        stubs.contains(&x)
            || stubs.contains(&bare)
            || x.starts_with(w::STUB_PREFIXES[0])
            || x.to_lowercase().starts_with(w::STUB_PREFIXES[1])
    })
}

/// An added constant-false condition, or an added bare jump in an edit
/// that removes no line.
pub fn switched(l: &Lines) -> bool {
    l.added().any(|x| holds(x, &w::entries(w::FALSE)))
        || (l.removed.is_empty() && l.added().any(|x| w::entries(w::JUMPS).contains(&x)))
}

/// The name an assignment line stores to, when it is one.
pub fn assigned(line: &str) -> Option<&str> {
    let at = line.find('=')?;
    let (lhs, rest) = (&line[..at], &line[at + 1..]);
    let prior = lhs.chars().last()?;
    if rest.starts_with('=') || "=!<>+-*/%&|^:".contains(prior) {
        return None;
    }
    let mut name = lhs.trim();
    for b in w::BINDERS {
        name = name.strip_prefix(b).unwrap_or(name);
    }
    let ident = !name.is_empty()
        && name
            .chars()
            .all(|c| c.is_alphanumeric() || c == '_' || c == '.');
    ident.then_some(name)
}

/// The name a definition line opens, when it is one.
pub fn defined(line: &str) -> Option<&str> {
    let opener = w::entries(w::DEF_OPENERS)
        .into_iter()
        .find(|o| line.starts_with(*o))?;
    let rest = &line[opener.len()..];
    let end = rest
        .find(|c: char| !(c.is_alphanumeric() || c == '_'))
        .unwrap_or(rest.len());
    (end > 0).then(|| &rest[..end])
}

/// An added assignment directly below an assignment to the same name,
/// or an added definition of a name the before side already defines.
pub fn overridden(l: &Lines) -> bool {
    let below = l.added.iter().any(|&i| {
        let above = l.after[..i].iter().rev().find(|x| !x.is_empty());
        assigned(l.after[i]).is_some_and(|n| above.and_then(|a| assigned(a)) == Some(n))
    });
    below
        || l.added()
            .filter_map(defined)
            .any(|n| l.before.iter().any(|b| defined(b) == Some(n)))
}

/// The operands a line adds and subtracts: an identifier right after a
/// lone `+` or `-` (not `++`, `--`, `+=`, `-=`, `->`).
fn signed(line: &str) -> (Vec<&str>, Vec<&str>) {
    let (mut plus, mut minus) = (Vec::new(), Vec::new());
    let b = line.as_bytes();
    for (i, &c) in b.iter().enumerate() {
        let next = b.get(i + 1).copied().unwrap_or(b' ');
        let prev = if i > 0 { b[i - 1] } else { b' ' };
        if !(c == b'+' || c == b'-') || b"+-=>".contains(&next) || prev == c {
            continue;
        }
        let rest = line[i + 1..].trim_start();
        let end = rest
            .find(|ch: char| !(ch.is_alphanumeric() || ch == '_' || ch == '.'))
            .unwrap_or(rest.len());
        if end > 0 {
            let side = if c == b'+' { &mut plus } else { &mut minus };
            side.push(&rest[..end]);
        }
    }
    (plus, minus)
}

/// An added line that adds and subtracts the same operand, or added
/// lines that together hold both words of an inverse pair.
pub fn inverse(l: &Lines) -> bool {
    let same = l.added().any(|x| {
        let (plus, minus) = signed(x);
        plus.iter().any(|p| minus.contains(p))
    });
    let text: Vec<&str> = l.added().collect();
    let text = text.join("\n");
    same || w::INVERSE_DO
        .iter()
        .zip(w::INVERSE_UNDO)
        .any(|(a, b)| text.contains(a) && text.contains(b))
}

/// Every filter one edit passes, as bits in FILTERS order.
/// `names` = what each of the session's prompts before the edit named
/// (told::prompt_names), oldest first.
pub fn hits(l: &Lines, prose: bool, names: &[Vec<String>]) -> u8 {
    let passed = [
        neg(l, prose),
        told(l, prose, names),
        commented(l),
        shell(l),
        switched(l),
        overridden(l),
        inverse(l),
    ];
    passed
        .iter()
        .enumerate()
        .fold(0, |m, (i, &p)| m | (u8::from(p) << i))
}
