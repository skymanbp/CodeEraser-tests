//! R14 and R15 of the flow-macro lane (BRIEF 13.2, 13.3) judged end to
//! end through the real core: a post-test loop (do-while, Lua's repeat)
//! runs its body at least once, its test after the body, a `continue`
//! reaching the test; a GNU statement expression makes its unit dynamic;
//! a synthetic statement never bounds an unreachable finding and a
//! number literal is true only as plain digits (node F2).
//! Each block names every finding its unit's judgment holds as
//! `kind line name`; a block with none holds none. The tables live in
//! flow_post_test_parts/, one per language family.

use crate::common::core_bin;
use crate::flow_post_test_parts::{C_FAMILY, MANAGED, STATEMENT_EXPRS, SYNTHETIC_TRUTH};
use codeeraser::corelink::Link;
use codeeraser::flow::lower::lower_file;
use codeeraser::flow::wire;
use codeeraser::scan::lang::Lang;
use std::path::Path;

const KINDS: [&str; 4] = ["unreachable", "dead_store", "unused_local", "unused_param"];

/// One block's findings, each `kind line name`, in the core's order.
fn findings(link: &mut Link, ext: &str, source: &str) -> Vec<String> {
    let lang = Lang::from_path(Path::new(&format!("x.{ext}"))).expect("a known extension");
    let lowered = lower_file(source, lang).expect("a flow language");
    let v = wire::judge(link, std::slice::from_ref(&lowered)).expect("a judgment");
    assert!(v.refused.is_empty(), "{:?}", v.refused);
    let unit = |nth: usize| lowered.units.iter().find(|u| u.nth == nth).expect("a unit");
    v.findings
        .iter()
        .map(|(_, nth, x)| {
            let u = unit(*nth);
            let name = usize::try_from(x.v).map_or(String::new(), |v| u.legend.var_name[v].clone());
            let line = match usize::try_from(x.seq) {
                Ok(s) if x.kind <= 1 => u.legend.stmt_at[s].0,
                _ => u.legend.var_at[x.v as usize].0,
            };
            format!("{} {line} {name}", KINDS[x.kind as usize])
                .trim_end()
                .to_owned()
        })
        .collect()
}

/// Every block of a table judged and compared; every difference is
/// reported with both sides.
fn run(table: &str) {
    let (mut link, _) = Link::open(&core_bin()).expect("open core");
    let mut failures = Vec::new();
    for block in table.split("\n====\n").map(str::trim) {
        let (top, rows) = block.split_once("\n----").expect("a `----`");
        let (head, source) = top.split_once('\n').expect("a head line");
        let want: Vec<&str> = rows
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty())
            .collect();
        let ext = head.split(" @@ ").next().unwrap_or_default();
        let got = findings(&mut link, ext, source);
        if want != got {
            failures.push(format!(
                "{head}:\n-- want\n{}\n-- got\n{}",
                want.join("\n"),
                got.join("\n")
            ));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n\n"));
}

#[test]
fn c_family_post_test_loops_judge_as_the_table_says() {
    run(C_FAMILY);
}

#[test]
fn managed_post_test_loops_judge_as_the_table_says() {
    run(MANAGED);
}

#[test]
fn statement_expressions_judge_as_the_table_says() {
    run(STATEMENT_EXPRS);
}

#[test]
fn synthetic_statements_and_number_truth_judge_as_the_table_says() {
    run(SYNTHETIC_TRUTH);
}
