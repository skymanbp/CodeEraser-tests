//! The write target's one reading (plan v2.36 step 7), `root::target`:
//! U1-U8 of the lane brief and the 7.1 cases, split from root.rs at
//! the 300-line wall.

use super::*;

/// A scratch project for the target reading: the root as the hook
/// spells it (absolutized), with `a.py` and `src/b.py` on disk.
fn target_project(tag: &str) -> (PathBuf, PathBuf) {
    let dir = scratch(tag);
    let root = std::path::absolute(&dir).expect("absolute");
    std::fs::create_dir_all(root.join("src")).expect("mkdir");
    std::fs::write(root.join("a.py"), "x = 1\n").expect("a.py");
    std::fs::write(root.join("src/b.py"), "y = 2\n").expect("b.py");
    (dir, root)
}

/// The scratch directories a case made, removed.
fn gone(dirs: &[&Path]) {
    for d in dirs {
        std::fs::remove_dir_all(d).ok();
    }
}

/// U1-U6 (plan v2.36 step 7): every spelling of one target under the
/// root reads as the root spells it; a consistent spelling comes back
/// byte for byte, a path outside comes back absolutized, an empty one
/// empty.
#[test]
fn a_write_target_is_read_under_the_root_as_the_root_is_spelled() {
    let (dir, root) = target_project("target");
    let t = |cwd: &Path, raw: &Path| target(&root, cwd, raw);
    let (a, b) = (root.join("a.py"), root.join("src").join("b.py"));
    let src = root.join("src");
    let new = root.join("new").join("deeper").join("n.py");
    let outside = scratch("target-out").join("o.py");
    let got = [
        t(&root, &a),
        t(&root, &src.join("..").join("a.py")),
        t(&root, &root.join(".").join("a.py")),
        t(&src, Path::new("b.py")),
        t(&src, Path::new("../a.py")),
        t(&root, &new),
        t(
            &root,
            &src.join("..").join("new").join("deeper").join("n.py"),
        ),
        t(&root, &outside),
        t(&root, Path::new("")),
    ];
    let empty = PathBuf::new();
    let want = [&a, &a, &a, &b, &a, &new, &new, &outside, &empty];
    for (i, (g, w)) in got.iter().zip(want).enumerate() {
        assert_eq!(g, w, "form {i}");
    }
    assert_eq!(t(&root, &a).as_os_str(), a.as_os_str(), "U1 byte for byte");
    gone(&[&dir, outside.parent().expect("dir")]);
}

/// U7: the drive letter in the other case, a directory of the root in
/// the other case and forward slashes are all spelled back as the root
/// spells them; and as the text `write_event` stores (ruling 7.2), the
/// reading of a forward-slash spelling holds the platform's back slashes
/// only, while a back-slash spelling comes back unchanged. `PathBuf`
/// equality reads both separators alike, so the text is compared.
#[cfg(windows)]
#[test]
fn a_windows_spelling_is_read_under_the_root() {
    let (dir, root) = target_project("target-win");
    let text = root.display().to_string();
    let flip = |c: char| match c.is_ascii_uppercase() {
        true => c.to_ascii_lowercase(),
        false => c.to_ascii_uppercase(),
    };
    let drive: String = text
        .chars()
        .take(1)
        .map(flip)
        .chain(text.chars().skip(1))
        .collect();
    let by_drive = target(&root, &root, &Path::new(&drive).join("a.py"));
    assert_eq!(by_drive, root.join("a.py"), "the root's drive letter");
    let upper = text.to_uppercase();
    let by_case = target(&root, &root, &Path::new(&upper).join("SRC").join("B.PY"));
    assert_eq!(
        by_case,
        root.join("src").join("b.py"),
        "the disk's own case below the root"
    );
    let slashed = format!("{}/src/b.py", text.replace('\\', "/"));
    let by_slash = target(&root, &root, Path::new(&slashed));
    assert_eq!(by_slash, root.join("src").join("b.py"));
    let stored = |raw: &str| {
        target(&root, &root, Path::new(raw))
            .to_string_lossy()
            .into_owned()
    };
    let back = root.join("src").join("b.py").to_string_lossy().into_owned();
    let read = [stored(&slashed), stored(&back)];
    assert!(
        !read[0].contains('/'),
        "no forward slash stored: {}",
        read[0]
    );
    assert_eq!(read, [back.clone(), back], "the stored text, byte for byte");
    gone(&[&dir]);
}

/// U7b: the root spelled exactly and a directory below it in the other
/// case: an existing file takes the disk's spelling; a file the write
/// creates in an existing directory takes the directory's disk spelling
/// and keeps its own name as typed.
#[cfg(windows)]
#[test]
fn a_letter_case_below_the_root_takes_the_disks_spelling() {
    let (dir, root) = target_project("target-win-below");
    let src = root.join("src");
    let got = [
        target(&root, &root, &root.join("SRC").join("B.PY")),
        target(&root, &root, &root.join("Src").join("New.py")),
    ];
    assert_eq!(got, [src.join("b.py"), src.join("New.py")]);
    gone(&[&dir]);
}

/// U8: the root reached through a symlinked ancestor, the target
/// spelled through the real directory, and the reverse.
#[cfg(unix)]
#[test]
fn a_linked_ancestor_is_read_under_the_root() {
    let (dir, real) = target_project("target-link");
    let link = scratch("target-link-l").join("l");
    std::os::unix::fs::symlink(&real, &link).expect("symlink");
    let via_real = target(&link, &link, &real.join("a.py"));
    assert_eq!(via_real, link.join("a.py"), "root through the link");
    let via_link = target(&real, &real, &link.join("src").join("b.py"));
    assert_eq!(
        via_link,
        real.join("src").join("b.py"),
        "root through the real dir"
    );
    gone(&[&dir, link.parent().expect("dir")]);
}

/// U8b: a link inside the project to a place inside it is read at its
/// real location (the scope judges that one); a link inside the project
/// pointing outside it comes back as written (the scope calls it
/// outside, as before).
#[cfg(unix)]
#[test]
fn a_link_inside_the_project_is_read_where_it_lands() {
    let away = scratch("target-link-away");
    let (dir, root) = target_project("target-link-in");
    std::os::unix::fs::symlink(root.join("src"), root.join("l")).expect("inner link");
    std::os::unix::fs::symlink(&away, root.join("out")).expect("outer link");
    let inner = target(&root, &root, &root.join("l").join("b.py"));
    let outer = target(&root, &root, &root.join("out").join("o.py"));
    assert_eq!(
        [inner, outer],
        [root.join("src").join("b.py"), root.join("out").join("o.py")]
    );
    gone(&[&dir, &away]);
}
