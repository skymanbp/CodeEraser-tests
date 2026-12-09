//! The flow-macro census (plan v2.36, lane v236-flowmacro parts A and
//! A2) — `#[ignore]`, a measurement that changes nothing: over the C,
//! C++ and Rust corpora of the flow exam at their pinned tips (lua,
//! fmt, ripgrep — also the change-set ledger's Rust corpus — and
//! codeeraser-flow), this repository at the lane's base and its C / C++
//! fixtures under contracts/fixtures (read past the walk, which
//! excludes them), every file lowered and judged whole by the real core
//! (flow_precision::flagged::judge_file). Per corpus: the units judged;
//! the units that invoke a jump macro their own file defines (F1, F2:
//! census/macros.rs, census/sites.rs) and the findings in them; the
//! units that invoke one only another file defines and the findings in
//! them; the units ruling R3 would skip, (a) and (b) apart, and the
//! findings in them; the findings ruling R2 would remove; and, after
//! both, the findings left in units invoking a cross-file jump macro
//! (census/rules.rs). Every counted finding's identity (commit, path,
//! line, unit, kind) and every jump macro go to CE_FLOWMACRO_OUT; the
//! corpora are public.
//!   CE_CORE_BIN=… CE_FLOWMACRO_CORPORA=<clones> CE_FLOWMACRO_OUT=<file> cargo test --test it -- --ignored flow_precision::census --nocapture

use super::flagged::{Judged, judge_file};
use crate::common::core_bin;
use codeeraser::corelink::Link;
use codeeraser::flow::lower::lower_file;
use codeeraser::flow_report::{Placed, kinds, place};
use codeeraser::scan::lang::Lang;
use files::{File, read};
use rules::R3;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::Path;

mod files;
mod macros;
mod rules;
mod sites;

/// The flow exam's C, C++ and Rust rows (eval_flow_parts/exams.rs), then
/// this repository at the lane's base, walked, and its fixtures: `name
/// clone tip prefix`, a prefix of `-` = the product's walk, any other
/// read past the walk.
const CORPORA: &str = "\
lua lua 0b29f408433e92953cc72b1d3e06c7ac8139e439 -
fmt fmt 6d71f74624be5daa548073ff8e4e0c8aa5476010 -
ripgrep ripgrep 3fce3b5bb0236da2df6d99672afb8a719642eca7 -
codeeraser-flow codeeraser-flow 5278e747f65687f8afa457395b82594f5f2978d1 -
codeeraser codeeraser 1de09093269efd336b8ce83c72e6d72d68c66b82 -
codeeraser-fixtures codeeraser 1de09093269efd336b8ce83c72e6d72d68c66b82 contracts/fixtures/";

/// One corpus: its tip and every jump macro any file of it defines.
struct Tree {
    tip: &'static str,
    jump: BTreeSet<String>,
}

/// One unit of a judged file.
struct At<'a> {
    j: &'a Judged,
    f: &'a File,
    tree: &'a Tree,
    nth: usize,
}

/// One tally of units and the findings in them.
#[derive(Default)]
struct Side {
    units: usize,
    judged: usize,
    by_kind: BTreeMap<String, usize>,
}

#[derive(Default)]
struct Tally {
    files: usize,
    lowered: usize,
    judged: usize,
    /// C++ variables of judged units, and those no flag exempts (R5's
    /// cost: captured and address-taken variables are never judged).
    cpp_vars: (usize, usize),
    sides: BTreeMap<&'static str, Side>,
}

/// The tallies in table order.
const SIDES: [&str; 7] = [
    "same",
    "cross",
    "r3a",
    "r3b",
    "r3a+lambda",
    "r3b+lambda",
    "r2",
];

/// The sides one unit falls on: its macro sides, R3's and whether R2
/// can apply; the macros named for the log.
fn unit_sides(f: &File, tree: &Tree, nth: usize) -> (Vec<&'static str>, Vec<String>) {
    let names = f.reading.invoked.get(&nth).cloned().unwrap_or_default();
    let own: Vec<String> = names
        .iter()
        .filter(|n| f.jump.contains(*n))
        .cloned()
        .collect();
    let other: Vec<String> = names
        .iter()
        .filter(|n| !f.jump.contains(*n) && tree.jump.contains(*n))
        .cloned()
        .collect();
    let r3: R3 = f.reading.r3.get(&nth).copied().unwrap_or_default();
    let mut sides = Vec::new();
    let flags = [
        ("same", !own.is_empty()),
        ("cross", !other.is_empty()),
        ("r3a", r3.a),
        ("r3b", r3.b),
        ("r3a+lambda", r3.a_lambda),
        ("r3b+lambda", r3.b_lambda),
    ];
    sides.extend(flags.iter().filter(|(_, on)| *on).map(|(s, _)| *s));
    (sides, own.into_iter().chain(other).collect())
}

/// Whether R2 removes the finding: an unused one whose variable the
/// unit spells in a template argument list.
fn r2_removes(f: &File, nth: usize, p: &Placed, kind: &str) -> bool {
    let spelled = f.reading.r2.get(&nth);
    kind.starts_with("unused")
        && p.var
            .as_ref()
            .is_some_and(|v| spelled.is_some_and(|s| s.contains(v)))
}

/// One finding's log line.
fn finding_line(which: &str, at: &At, p: &Placed, kind: &str, macros: &[String]) -> String {
    format!(
        "finding {which} {} {}:{}-{} {} {kind} var={:?} judged={} macros={macros:?}\n",
        at.tree.tip, at.f.path, p.line, p.line_end, p.unit, p.var, p.judged
    )
}

/// One unit counted on each of its sides; after R2 and R3 a finding in
/// a cross-file unit is logged again as `remain`.
fn count_unit(at: &At, t: &mut Tally, log: &mut String) {
    let (j, f, tree, nth) = (at.j, at.f, at.tree, at.nth);
    let (sides, macros) = unit_sides(f, tree, nth);
    let judged =
        j.done.units.iter().any(|u| u.nth == nth && !u.dynamic) && !j.refused.contains_key(&nth);
    for &s in &sides {
        let side = t.sides.entry(s).or_default();
        side.units += 1;
        side.judged += usize::from(judged);
        let _ = writeln!(
            log,
            "unit {s} {} {} {}",
            tree.tip,
            f.path,
            unit_state(j, nth)
        );
    }
    let skipped = sides.iter().any(|s| matches!(*s, "r3a" | "r3b"));
    for fd in j.findings.get(&nth).into_iter().flatten() {
        let p = place(&j.done, nth, fd).expect("placed");
        let kind = kinds()[usize::from(p.kind)].name.to_string();
        let r2 = r2_removes(f, nth, &p, &kind);
        let mut on: Vec<&str> = sides.clone();
        on.extend(r2.then_some("r2"));
        on.extend((sides.contains(&"cross") && !skipped && !r2).then_some("remain"));
        for s in on {
            *t.sides
                .entry(s)
                .or_default()
                .by_kind
                .entry(kind.clone())
                .or_default() += 1;
            log.push_str(&finding_line(s, at, &p, &kind, &macros));
        }
    }
}

/// One file counted into the tally.
fn count(link: &mut Link, f: &File, tree: &Tree, t: &mut Tally, log: &mut String) {
    let done = lower_file(&f.text, f.lang).expect("flow language");
    let j: Judged = judge_file(link, done, &f.path);
    t.files += 1;
    t.lowered += j.done.units.len();
    let live = |u: &&codeeraser::flow::lower::Unit| !u.dynamic && !j.refused.contains_key(&u.nth);
    t.judged += j.done.units.iter().filter(live).count();
    let exempt = |row: &[i64; 3]| row[2] & 0b1010 != 0;
    for u in j
        .done
        .units
        .iter()
        .filter(live)
        .filter(|_| f.lang == Lang::Cpp)
    {
        t.cpp_vars.0 += u.vars.len();
        t.cpp_vars.1 += u.vars.iter().filter(|r| !exempt(r)).count();
    }
    let r = &f.reading;
    let mut nths: BTreeSet<usize> = r.invoked.keys().chain(r.r3.keys()).copied().collect();
    nths.extend(j.findings.keys());
    for nth in nths {
        let at = At {
            j: &j,
            f,
            tree,
            nth,
        };
        count_unit(&at, t, log);
    }
}

/// A unit's place, name and state: judged, dynamic, refused or left
/// out by the lowering.
fn unit_state(j: &Judged, nth: usize) -> String {
    if let Some(u) = j.done.units.iter().find(|u| u.nth == nth) {
        let state = match (u.dynamic, j.refused.get(&nth)) {
            (_, Some(r)) => format!("refused({r})"),
            (true, None) => "dynamic".to_string(),
            (false, None) => "judged".to_string(),
        };
        return format!("{}-{} {} {state}", u.start_line, u.end_line, u.name);
    }
    let left = j.done.unlowered.iter().find(|u| u.nth == nth);
    left.map_or(format!("nth{nth} ?"), |u| {
        format!("{} {} unlowered({})", u.start_line, u.name, u.reason)
    })
}

/// The table line of one corpus.
fn table_line(name: &str, tree: &Tree, t: &Tally) -> String {
    let mut line = format!(
        "{name} {}: files {} lowered {} judged {} jump-macros {} cpp-vars {} judged-vars {}",
        tree.tip,
        t.files,
        t.lowered,
        t.judged,
        tree.jump.len(),
        t.cpp_vars.0,
        t.cpp_vars.1
    );
    for s in SIDES.iter().chain(&["remain"]) {
        let side = t.sides.get(s);
        let (units, judged) = side.map_or((0, 0), |x| (x.units, x.judged));
        let kinds = side
            .map(|x| format!("{:?}", x.by_kind))
            .unwrap_or_else(|| "{}".into());
        let _ = write!(
            line,
            " | {s}: units {units} judged {judged} findings {kinds}"
        );
    }
    line + "\n"
}

/// One corpus counted from its table row: its table line; its macros,
/// units and findings appended to `log`.
fn census_of(link: &mut Link, base: &str, row: &'static str, log: &mut String) -> String {
    let [name, clone, tip, prefix] =
        <[&str; 4]>::try_from(row.split(' ').collect::<Vec<_>>()).expect("row");
    let repo = crate::eval_support::corpus::pinned_at(Path::new(base), clone, tip);
    let files = read(
        &repo.to_string_lossy(),
        name,
        tip,
        (prefix != "-").then_some(prefix),
        log,
    );
    let jump = files.iter().flat_map(|f| f.jump.iter().cloned()).collect();
    let tree = Tree { tip, jump };
    let mut t = Tally::default();
    for f in &files {
        count(link, f, &tree, &mut t, log);
    }
    table_line(name, &tree, &t)
}

#[test]
#[ignore = "reads the pinned corpus clones and the real core"]
fn flow_macro_census() {
    let [base, out] = ["CE_FLOWMACRO_CORPORA", "CE_FLOWMACRO_OUT"]
        .map(|k| std::env::var(k).unwrap_or_else(|_| panic!("{k} names the clones / the log")));
    let (mut link, _) = Link::open(&core_bin()).expect("open core");
    let (mut log, mut table) = (String::new(), String::new());
    for row in CORPORA.lines() {
        table += &census_of(&mut link, &base, row, &mut log);
    }
    print!("{table}");
    std::fs::write(&out, table + &log).expect("write the census log");
}
