//! The residue exam's gate (plan v2.36 step 1; the exam is
//! contracts/eval/residue-cases-v1.json, the design
//! docs/reference/residue-track.md §4, §5 and §7). The exam came
//! before the rules it examines: every case names the row it serves,
//! the verdict plan v2.36 wants, and the plan step that turns the row
//! on. Three legs:
//!
//! - shape: ids unique, class and row from the closed lists, every
//!   row with a site and a clean case, steps in range, each side a
//!   small file of the language its path names;
//! - tombstone today: every tombstone case through the product's own
//!   path (`tombstone::measure`, judged by the core over one link, as
//!   it/tombstone_replay.rs does). A live row must read its verdict; a
//!   row a later step turns on must yield no site yet — prompts and
//!   subjects are not inputs until step 2;
//! - cancel: shape only (no product code before steps 5–6); the leg
//!   prints how many cases wait;
//! - cancel, step 5: every `commented` and `shell` case through the
//!   measuring side (`cancel::measure_with`, judged by the core's `cancel/1`
//!   over one link) must read its verdict — no leg reads the kinds yet
//!   (plan v2.36 step 5 ships them `off`), the definitions are examined
//!   directly;
//! - cancel, step 6: every `switched`, `overridden` and `inverse` case
//!   the same way, each side's flow judgment asked over the same link
//!   (`cancel::measure_with`, `cancel::flowed::over`).

use codeeraser::cancel;
use codeeraser::scan::lang::Lang;
use codeeraser::tombstone::{self, PairText, Policy, wire};
use serde_json::Value;
use std::collections::BTreeSet;
use std::path::Path;

const EXAM: &str = "contracts/eval/residue-cases-v1.json";
const SCHEMA: &str = "ce.residue-cases/1";
pub(crate) const TOMBSTONE_ROWS: [&str; 5] = [
    "erased-prose",
    "erased-label",
    "instructed-avoid",
    "instructed-remove",
    "mark-vocabulary",
];
pub(crate) const CANCEL_ROWS: [&str; 5] =
    ["commented", "shell", "switched", "overridden", "inverse"];
/// The rows the shipped product judges (step 0). A later step that
/// turns a row on adds it here, and its cases start reading verdicts.
const LIVE: [&str; 2] = ["erased-prose", "erased-label"];

/// The exam's cases, schema checked (the instruction leg reads them too).
pub(crate) fn cases() -> Vec<Value> {
    let path = crate::common::repo_root().join(EXAM);
    let doc: Value =
        serde_json::from_str(&std::fs::read_to_string(&path).expect(EXAM)).expect(EXAM);
    assert_eq!(doc["schema"], SCHEMA, "{EXAM}: schema");
    doc["cases"].as_array().expect("cases").clone()
}

fn s<'a>(c: &'a Value, key: &str) -> &'a str {
    c[key].as_str().unwrap_or_default()
}

/// One side's text: the exam keeps a file as its lines.
pub(crate) fn text(lines: &Value) -> String {
    let lines: Vec<&str> = lines
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .collect();
    format!("{}\n", lines.join("\n"))
}

/// Every file of a case — the primary one, then `also` — as
/// (path, lang, before, after).
fn files(c: &Value) -> Vec<(String, String, String, String)> {
    let also = c["also"].as_array().into_iter().flatten();
    std::iter::once(c)
        .chain(also)
        .map(|f| {
            (
                s(f, "path").into(),
                s(f, "lang").into(),
                text(&f["before"]),
                text(&f["after"]),
            )
        })
        .collect()
}

fn rows_of(class: &str) -> &'static [&'static str] {
    match class {
        "tombstone" => &TOMBSTONE_ROWS,
        "cancel" => &CANCEL_ROWS,
        other => panic!("class {other:?} is not in the closed list"),
    }
}

/// One case's own shape: its row, step, texts and inputs.
fn case_shape(c: &Value) {
    let (id, row, step) = (s(c, "id"), s(c, "row"), c["step"].as_u64());
    assert!(rows_of(s(c, "class")).contains(&row), "{id}: row {row:?}");
    let step = step
        .filter(|n| *n <= 7)
        .unwrap_or_else(|| panic!("{id}: step out of 0..=7"));
    assert_eq!(
        step == 0,
        LIVE.contains(&row),
        "{id}: step 0 is exactly the live rows"
    );
    assert!(
        c["site"].is_boolean() && !s(c, "why").is_empty(),
        "{id}: site and why"
    );
    for (path, lang, before, after) in files(c) {
        let named = Lang::judged_path(Path::new(&path)).map(Lang::name);
        assert_eq!(named, Some(lang.as_str()), "{id}: {path} is {lang}");
        for side in [&before, &after] {
            assert!(
                (15..=40).contains(&side.lines().count()),
                "{id}: {path} is 15-40 lines a side"
            );
        }
    }
    let (_, _, before, after) = &files(c)[0];
    assert_ne!(before, after, "{id}: the case changes its file");
    let prompts = c["prompts"].as_array().into_iter().flatten();
    assert!(
        prompts
            .clone()
            .all(|p| p.as_str().is_some_and(|t| !t.is_empty())),
        "{id}: prompts"
    );
    let told = prompts.count() > 0 || !s(c, "subject").is_empty();
    assert!(
        !row.starts_with("instructed-") || told,
        "{id}: an instructed row needs an instruction"
    );
}

#[test]
fn residue_cases_shape() {
    let all = cases();
    let mut ids = BTreeSet::new();
    for c in &all {
        assert!(
            ids.insert(s(c, "id").to_string()),
            "duplicate id {}",
            s(c, "id")
        );
        case_shape(c);
    }
    for row in TOMBSTONE_ROWS.iter().chain(&CANCEL_ROWS) {
        for want in [true, false] {
            let has = all.iter().any(|c| s(c, "row") == *row && c["site"] == want);
            assert!(has, "row {row} has no case with site = {want}");
        }
    }
}

/// How many sites today's product finds in one case's changeset.
fn sites_today(c: &Value, link: &mut codeeraser::corelink::Link) -> usize {
    let files = files(c);
    let pairs: Vec<PairText> = files
        .iter()
        .map(|(path, _, before, after)| PairText {
            rel: path,
            before,
            after,
            lang: Lang::judged_path(Path::new(path)).expect("a judged path"),
        })
        .collect();
    let f = tombstone::measure(
        &pairs,
        &tombstone::Session::default(),
        &tombstone::instruct::Binding::default(),
        &Policy::default(),
    );
    if f.rows.is_empty() {
        return 0;
    }
    let j = wire::judge(link, &f, None).unwrap_or_else(|why| panic!("{}: {why}", s(c, "id")));
    j.sites.len()
}

#[test]
fn residue_cases_tombstone_today() {
    let mut link = codeeraser::corelink::judged::open(&crate::common::core_bin(), wire::CAP)
        .expect("a core offering tombstone/1");
    for c in cases().iter().filter(|c| c["class"] == "tombstone") {
        let (id, row) = (s(c, "id"), s(c, "row"));
        let sites = sites_today(c, &mut link);
        if LIVE.contains(&row) {
            let want = c["site"] == true;
            assert_eq!(
                sites > 0,
                want,
                "{id}: row {row} reads {sites} site(s), the exam wants site = {want}"
            );
        } else {
            let step = c["step"].as_u64().unwrap_or_default();
            assert_eq!(
                sites, 0,
                "{id}: row {row} already yields {sites} site(s); plan v2.36 step {step} turns it on"
            );
        }
    }
}

/// The rows plan v2.36 step 5 defines.
const CANCEL_STEP5: [&str; 2] = ["commented", "shell"];

/// The rows plan v2.36 step 6 defines.
const CANCEL_STEP6: [&str; 3] = ["switched", "overridden", "inverse"];

/// How many cancel sites one case's changeset holds, every file
/// measured — each side's flow judgment asked over the same link
/// (`cancel::measure_with`, `cancel::flowed::over`) — and the rows
/// judged in one request.
fn cancel_sites(c: &Value, link: &mut codeeraser::corelink::Link) -> usize {
    let mut all = cancel::Measured::default();
    for (path, _, before, after) in files(c) {
        let lang = Lang::judged_path(Path::new(&path)).expect("a judged path");
        let m = cancel::measure_with(&before, &after, lang, &mut cancel::flowed::over(link));
        assert_eq!(m.flow_unread, 0, "{}: {:?}", s(c, "id"), m.flow_why);
        all.rows.extend(m.rows);
    }
    let judged = cancel::wire::judge(link, &all, &cancel::leg::Armed::every("observe", 0));
    judged
        .unwrap_or_else(|why| panic!("{}: {why}", s(c, "id")))
        .sites
        .len()
}

/// Every case of these rows that does not read its verdict, named.
fn cancel_exam(rows: &[&str]) -> Vec<String> {
    let cap = cancel::wire::CAP;
    let mut link = codeeraser::corelink::judged::open(&crate::common::core_bin(), cap)
        .expect("a core offering cancel/1");
    let mut wrong = Vec::new();
    for c in cases().into_iter().filter(|c| rows.contains(&s(c, "row"))) {
        let (sites, want) = (cancel_sites(&c, &mut link), c["site"] == true);
        if (sites > 0) != want {
            wrong.push(format!(
                "{}: {sites} site(s), the exam wants site = {want}",
                s(&c, "id")
            ));
        }
        // A case may name the exact count it wants (`sites`).
        let exact = c["sites"].as_u64().map(|n| n as usize);
        if exact.is_some_and(|n| n != sites) {
            wrong.push(format!(
                "{}: {sites} site(s), the exam wants {exact:?}",
                s(&c, "id")
            ));
        }
    }
    wrong
}

#[test]
fn residue_cases_cancel_step5() {
    let wrong = cancel_exam(&CANCEL_STEP5);
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn residue_cases_cancel_step6() {
    let wrong = cancel_exam(&CANCEL_STEP6);
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn residue_cases_cancel_pending() {
    let pending = cases().iter().filter(|c| c["class"] == "cancel").count();
    assert!(pending > 0, "the exam carries cancel cases");
    println!(
        "residue exam: {pending} cancel cases pending (no product code before plan v2.36 steps 5-6)"
    );
}
