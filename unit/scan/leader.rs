use super::*;
use std::path::Path;

/// One row per line: `extension | c (a comment line) or d (a docstring
/// line) | the line | its body`; the body is the text after the last
/// ` |`, trimmed. Synthetic text only.
const ROWS: &str = r#"
rs | c | /// old_helper was used | old_helper was used
rs | c |     //! to read the rows. | to read the rows.
rs | c | //// banner | banner
rs | c | /** opens here | opens here
rs | c |  * used to | used to
rs | c |  */ |
rs | c |  * read rows. */ | read rows.
py | c | ## used to | used to
py | d | r"""It used to | It used to
py | d | read the rows.""" | read the rows.
py | d | # kept in a docstring | # kept in a docstring
hs | c | -- | It used to | It used to
hs | c | {- read -} | read
lua | c | --- used to | used to
lua | c | --[[ read ]] | read
R | c | #' used to | used to
go | c | // used to | used to
md | c | // stays | // stays
"#;

#[test]
fn a_comment_line_loses_its_leader_and_keeps_its_body() {
    for row in ROWS.lines().filter(|l| !l.trim().is_empty()) {
        let cells: Vec<&str> = row.splitn(3, " | ").collect();
        let (line, want) = cells[2].rsplit_once(" |").expect("a body cell");
        let path = format!("x.{}", cells[0]);
        let lang = Lang::from_path(Path::new(&path)).expect("a language");
        assert_eq!(
            body(lang, line, cells[1] == "c"),
            want.trim(),
            "row `{row}`"
        );
    }
}
