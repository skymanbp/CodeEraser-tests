//! The spellings the hook-target battery writes under, and case E: the
//! agreement pin between `root::target` and the scan walk's own reading
//! of "inside the root" (`walk::in_scope`, `walk::contained`), which are
//! two spellings of one rule kept in two files.

use codeeraser::root::target;
use codeeraser::scan::walk::{contained, in_scope};
use std::path::{Path, PathBuf};

/// The test harness's spelling (forward slashes, as the envelope
/// helpers write it).
fn slashed(p: &Path) -> String {
    p.display().to_string().replace('\\', "/")
}

/// `rel` under `dir` as the root spells it, then through `sub/..`, and
/// with `case` on Windows two letter-case spellings: the root's own
/// letters upper-cased, and (when `rel` has a directory) the root exact
/// with that directory upper-cased. The file's own name is kept as
/// written, so a file the write creates keeps its name.
pub fn spellings(dir: &Path, rel: &str, case: bool) -> Vec<String> {
    let mut out = vec![
        slashed(&dir.join(rel)),
        slashed(&dir.join("sub").join("..").join(rel)),
    ];
    if case && cfg!(windows) {
        out.push(format!("{}/{rel}", slashed(dir).to_uppercase()));
        if let Some((top, rest)) = rel.split_once('/') {
            out.push(format!("{}/{}/{rest}", slashed(dir), top.to_uppercase()));
        }
    }
    out
}

/// E: for every form, the walk's scope answers the raw path and the
/// read target alike, and the read target lies under the root exactly
/// when the walk's containment says the raw path does (an excluded
/// path included: inside, though out of scope).
#[test]
fn the_target_reading_agrees_with_the_walk() {
    let dir = crate::common::tmp("target-agree");
    crate::common::write_all(
        &dir,
        &[
            ("a.py", "x = 1\n"),
            ("src/b.py", "y = 2\n"),
            ("vendor/v.py", "z = 3\n"),
        ],
    );
    let root = std::path::absolute(&dir).expect("absolute");
    let outside = crate::common::tmp("target-agree-out").join("o.py");
    let src = root.join("src");
    let mut forms: Vec<(PathBuf, PathBuf)> = vec![
        (root.clone(), root.join("a.py")),
        (root.clone(), src.join("..").join("a.py")),
        (root.clone(), root.join(".").join("a.py")),
        (src.clone(), PathBuf::from("b.py")),
        (src.clone(), PathBuf::from("../a.py")),
        (root.clone(), root.join("new").join("deeper").join("n.py")),
        (root.clone(), outside.clone()),
        (root.clone(), root.join("vendor").join("v.py")),
    ];
    forms.extend(platform_forms(&root));
    let excludes = ["vendor/".to_string()];
    for (cwd, raw) in &forms {
        let full = cwd.join(raw);
        let read = target(&root, cwd, raw);
        let scoped = (
            in_scope(&root, &full, &excludes),
            in_scope(&root, &read, &excludes),
        );
        assert_eq!(scoped.0, scoped.1, "scope of {raw:?}");
        let inside = contained(&root, &full.to_string_lossy()).is_some();
        assert_eq!(
            read.strip_prefix(&root).is_ok(),
            inside,
            "{raw:?} read as {read:?}"
        );
    }
    std::fs::remove_dir_all(&dir).ok();
}

/// U7's forms under Windows: the drive letter and the root's letters in
/// the other case, forward slashes.
#[cfg(windows)]
fn platform_forms(root: &Path) -> Vec<(PathBuf, PathBuf)> {
    let text = root.display().to_string();
    let drive = match text.chars().next() {
        Some(c) if c.is_ascii_uppercase() => c.to_ascii_lowercase(),
        Some(c) => c.to_ascii_uppercase(),
        None => return Vec::new(),
    };
    let lowered = format!("{drive}{}", &text[1..]);
    vec![
        (root.to_path_buf(), Path::new(&lowered).join("a.py")),
        (
            root.to_path_buf(),
            Path::new(&text.to_uppercase()).join("a.py"),
        ),
        (
            root.to_path_buf(),
            PathBuf::from(format!("{}/src/b.py", slashed(root))),
        ),
    ]
}

/// U8's forms under Unix: the root reached through a symlinked
/// ancestor and the target through the real directory, and the reverse
/// is the same reading seen from the link (the link is made here).
#[cfg(unix)]
fn platform_forms(root: &Path) -> Vec<(PathBuf, PathBuf)> {
    let link = crate::common::tmp("target-agree-link").join("l");
    std::os::unix::fs::symlink(root, &link).expect("symlink");
    vec![
        (root.to_path_buf(), link.join("a.py")),
        (link.clone(), link.join("src").join("b.py")),
    ]
}
