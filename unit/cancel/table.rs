//! The cancel unit legs' tables (plan v2.36 step 5): one line per case,
//! cells split by ` | `, `⏎` standing for a line break inside a cell;
//! the last cell is the answer the case wants.

use crate::cancel::{Measured, measure};
use crate::scan::lang::Lang;

/// Every line whose answer (`answer` over the cells before the last)
/// differs from its last cell, with the answer it got.
pub(crate) fn mismatches(table: &str, answer: impl Fn(&[String]) -> String) -> Vec<String> {
    let mut wrong = Vec::new();
    for line in table.lines() {
        let cells: Vec<String> = line
            .split(" | ")
            .map(|c| c.trim().replace('⏎', "\n"))
            .collect();
        let (want, given) = cells.split_last().expect("a case has cells");
        let got = answer(given);
        if got != *want {
            wrong.push(format!("{line}  =>  got {got}"));
        }
    }
    wrong
}

/// Every case of a measured table holds, named when one does not:
/// `kind`'s rows and the counts aside, as `measured` writes them.
pub(crate) fn holds(kind: u8, table: &str) {
    let wrong = mismatches(table, |cells| measured(kind, cells));
    assert!(wrong.is_empty(), "kind {kind}:\n{}", wrong.join("\n"));
}

/// A language by its table name: one that parses, or a document
/// language.
pub(crate) fn lang(name: &str) -> Lang {
    Lang::with_grammar()
        .chain([Lang::Markdown, Lang::Html])
        .find(|l| l.name() == name)
        .unwrap_or_else(|| panic!("no language {name}"))
}

/// One measured pair as text: the rows of `kind` as `line,tokens,old,
/// new,extra` joined by `;` (`-` = none), then the counts aside as
/// `degraded,far,consts,unread,unparsed`.
pub(crate) fn measured(kind: u8, cells: &[String]) -> String {
    let (before, after) = (cells[1].clone() + "\n", cells[2].clone() + "\n");
    let Measured {
        rows,
        degraded,
        far,
        consts,
        unread,
        unparsed,
        ..
    } = measure(&before, &after, lang(&cells[0]));
    let rows = joined(
        rows.iter()
            .filter(|r| r.kind == kind)
            .map(|r| format!("{},{},{},{},{}", r.line, r.tokens, r.old, r.new, r.extra)),
        ";",
    );
    format!("{rows} / {degraded},{far},{consts},{unread},{unparsed}")
}

/// One measured pair's unit near misses: `rearity`, then the collapsed
/// units' before tokens joined by `,` (`-` = none).
pub(crate) fn units_aside(cells: &[String]) -> String {
    let (before, after) = (cells[1].clone() + "\n", cells[2].clone() + "\n");
    let m = measure(&before, &after, lang(&cells[0]));
    let rearity = joined(m.rearity.iter().map(usize::to_string), ",");
    let collapsed = joined(m.collapsed.iter().map(u32::to_string), ",");
    format!("{rearity} / {collapsed}")
}

/// Items joined by `sep`, `-` when there are none.
fn joined(items: impl Iterator<Item = String>, sep: &str) -> String {
    let items: Vec<String> = items.collect();
    if items.is_empty() {
        "-".to_owned()
    } else {
        items.join(sep)
    }
}
