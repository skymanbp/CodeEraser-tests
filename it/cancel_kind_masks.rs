//! Each cancel kind measured alone (plan v2.36 step 7): a hook leg reads
//! only the kinds that are on (`cancel::On`), so a project with one kind
//! on must still find that kind's site, and a mask without the kind must
//! find none of it. For every kind, the exam's first single-site case of
//! that row (contracts/eval/residue-cases-v1.json) is measured under each
//! single-kind mask, each side's flow judgment asked over the core link,
//! and the rows judged by cancel/1.

use codeeraser::cancel::{self, On, leg::Armed};
use codeeraser::scan::lang::Lang;
use serde_json::Value;
use std::path::Path;

/// The exam's row names in kind-code order (CE.Cancel's kindNames).
const KINDS: [&str; 5] = ["commented", "switched", "overridden", "inverse", "shell"];

/// The first case of `row` that is one file and one site.
fn single_site(cases: &[Value], row: &str) -> Value {
    cases
        .iter()
        .find(|c| {
            c["row"] == row
                && c["site"] == true
                && c.get("also").is_none()
                && c["sites"].as_u64().unwrap_or(1) == 1
        })
        .unwrap_or_else(|| panic!("no single-site {row} case"))
        .clone()
}

/// The kinds of the judged sites of `case` measured under `on`.
fn site_kinds(case: &Value, on: On, link: &mut codeeraser::corelink::Link) -> Vec<u8> {
    let path = case["path"].as_str().expect("path");
    let lang = Lang::judged_path(Path::new(path)).expect("a judged path");
    let text = crate::residue_cases::text;
    let (before, after) = (text(&case["before"]), text(&case["after"]));
    let m = cancel::measure_on(&before, &after, lang, &mut cancel::flowed::over(link), on);
    let judged = cancel::wire::judge(link, &m, &Armed::every("observe", 0)).expect("judged");
    judged.sites.iter().map(|&i| m.rows[i].kind).collect()
}

#[test]
fn each_kind_alone_finds_its_own_site_and_no_other_mask_does() {
    let cases = crate::residue_cases::cases();
    let mut link =
        codeeraser::corelink::judged::open(&crate::common::core_bin(), cancel::wire::CAP)
            .expect("a core offering cancel/1");
    for (kind, row) in (0u8..).zip(KINDS) {
        let case = single_site(&cases, row);
        let id = case["id"].as_str().unwrap_or_default().to_owned();
        assert_eq!(
            site_kinds(&case, On(1 << kind), &mut link),
            [kind],
            "{id} ({row}) alone"
        );
        for other in (0u8..5).filter(|&k| k != kind) {
            let found = site_kinds(&case, On(1 << other), &mut link);
            assert!(
                !found.contains(&kind),
                "{id} ({row}) under kind {other} alone: {found:?}"
            );
        }
    }
}
