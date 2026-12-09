use super::*;
use crate::guard::envelope::{Envelope, ToolInput};
use crate::testutil::scratch;

/// An off class returns before anything is read: the write below
/// comments out a whole body (a kind-0 candidate), and without a
/// declared `[cancel] tier` — no config, or a config without the table,
/// or a table with a budget alone — the leg answers None at its first
/// statement (`leg::armed`), before `judged_pair` reads the file and
/// before either side is parsed.
#[test]
fn an_off_class_returns_before_any_read_or_parse() {
    let dir = scratch("guard-cancel-off");
    let path = dir.join("a.py");
    let before = "def f(a, b):\n    t = a + b\n    u = t * 2\n    return u\n";
    std::fs::write(&path, before).expect("seed");
    let after = "def f(a, b):\n    # t = a + b\n    # u = t * 2\n    return a\n";
    let env = Envelope {
        tool_name: "Write".into(),
        tool_input: ToolInput {
            file_path: path.to_string_lossy().into_owned(),
            content: after.into(),
            ..ToolInput::default()
        },
        ..Envelope::default()
    };
    let off = [
        None,
        Some(toml::from_str::<Config>("").expect("empty")),
        Some(toml::from_str::<Config>("[cancel]\nbudget = 0\n").expect("budget")),
    ];
    for cfg in off {
        let fenced = cfg.map(|c| (c, Fence::None));
        assert!(observe(&dir, &env, fenced.as_ref(), after, None).is_none());
    }
    // the same pair is a candidate the moment the class is read
    let m = crate::cancel::measure(before, after, crate::scan::lang::Lang::Python);
    assert_eq!(m.rows.len(), 1, "{m:?}");
}
