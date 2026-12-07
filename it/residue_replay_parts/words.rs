//! Every word list the sample leg's filters read, in one place so the
//! lists are reviewable (BRIEF2 "Deterministic choice"). The filters are
//! deliberately broad — they pick what the labellers look at, they are
//! not rules — so a list here is never a rule's table. ASCII entries
//! are matched against lower-cased text.

/// Negation, absence and retrospective words (stratum `neg`), `|`
/// between entries (one string, so the list reads as one line of the
/// table; `not ` keeps its space).
pub const NEG: &str = "no longer|removed|deleted|not |n't|without|never|deprecated|legacy|\
formerly|kept for|compat|no more|不再|已删|移除|去掉|没有|不包含|不涉及|废弃|兼容|保留|不要";

/// Instruction-frame words (stratum `told`), `|` between entries. ASCII
/// ones match on word boundaries; the bare `别` is too broad, so only its
/// writing verbs are listed.
pub const TOLD: &str = "remove|delete|drop|get rid of|strip|don't|do not|never|no more|\
去掉|删掉|删除|移除|拿掉|不要|别写|别加|别提|别用|不许|禁止";

/// The quote pairs a `told` window's quoted span sits in, as two
/// parallel lists: backticks, straight and curly quotes, 「」, 《》.
pub const QUOTE_OPEN: [&str; 7] = ["`", "\"", "'", "“", "‘", "「", "《"];
pub const QUOTE_CLOSE: [&str; 7] = ["`", "\"", "'", "”", "’", "」", "》"];

/// The entries of a `|` list.
pub fn entries(list: &'static str) -> Vec<&'static str> {
    list.split('|').collect()
}

/// How many of the session's latest prompts `told` reads.
pub const TOLD_PROMPTS: usize = 20;
/// How many characters after a frame word a `told` window holds.
pub const TOLD_WINDOW: usize = 60;
/// The shortest ASCII candidate; the shortest wide run; the window a
/// long wide run is matched by.
pub const TOLD_MIN: [usize; 3] = [4, 2, 4];

/// Stub bodies, matched against a whole trimmed line, a trailing `;`
/// allowed (stratum `shell`); `|` between entries, as below.
pub const STUBS: &str = "pass|return None|return null|return;|...|unimplemented!()|todo!()|{}";

/// Stub bodies matched as a prefix of the trimmed line; the second one
/// case-insensitively.
pub const STUB_PREFIXES: [&str; 2] = [
    "raise NotImplementedError",
    "throw new error(\"not implemented",
];

/// Constant-false conditions (stratum `switched`).
pub const FALSE: &str =
    "if False|if 0|if (false|if (0)|#if 0|&& false|and False|while False|while (false";

/// A bare jump: an added one in an edit that removes nothing switches
/// the rest of a block off (stratum `switched`).
pub const JUMPS: &str = "return|return;|continue|continue;|break|break;";

/// Inverse pairs, as two parallel lists (stratum `inverse`).
pub const INVERSE_DO: [&str; 5] = ["append", "push", "add", "insert", "+="];
pub const INVERSE_UNDO: [&str; 5] = ["remove", "pop", "discard", "delete", "-="];

/// The first non-blank characters of a comment line, and the closers
/// stripped from the end of its body.
pub const COMMENT_LEADERS: [&str; 6] = ["<!--", "/*", "//", "--", "#", "*"];
pub const COMMENT_CLOSERS: [&str; 2] = ["-->", "*/"];

/// The last characters of a comment body that looks like code (the
/// broad arm of stratum `commented`).
pub const CODE_ENDS: [char; 5] = [';', '{', '}', ')', ':'];

/// Keywords that open a definition (stratum `overridden`).
pub const DEF_OPENERS: &str = "def |async def |fn |pub fn |function |func |class |pub(crate) fn ";

/// Declaration words stripped from an assignment's left side.
pub const BINDERS: [&str; 5] = ["let mut ", "let ", "var ", "const ", "self."];
