//! The residue classes' factory table against their records (plan v2.36
//! step 7, piece 6): the core's table (CE.Cancel.Factory, read off the
//! definition package's `factory`) must be exactly what the criterion
//! fixed before the readings allows, row by row — a row ships `deny`
//! iff its record holds at least one true site, at least 400 events,
//! and events with a strict-false site at most 1 % of them; else the
//! cancel kind ships `off`, and the tombstone class's instruction-only
//! sites stay capped at `warn`. The records: the cancel holdout's
//! frozen `record` (contracts/eval/cancel-holdout-v1.json), the
//! tombstone record's corpus rows as docs/FPR-TOMBSTONE.md states them
//! (its latest self-repository round and the requests tail), and the
//! instruction rows of docs/FPR-RESIDUE.md. The battery flips one row
//! of a copy of each record and sees the verdict flip.

use serde_json::Value;

const HOLDOUT: &str = "contracts/eval/cancel-holdout-v1.json";
const TOMBSTONE_BOOK: &str = "docs/FPR-TOMBSTONE.md";
const RESIDUE_BOOK: &str = "docs/FPR-RESIDUE.md";
/// The self-repository round the factory table cites (the CHANGELOG
/// entry and docs/FPR-RESIDUE.md name the same): it must be the book's
/// latest self row.
const SELF_ROUND: &str = "第十一轮";

/// One row's record: true sites, events, events with a strict-false
/// site.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Reading {
    trues: u64,
    events: u64,
    falses: u64,
}

/// The criterion, fixed before the readings (docs/FPR-RESIDUE.md).
fn allows(r: Reading) -> bool {
    r.trues >= 1 && r.events >= 400 && r.falses * 100 <= r.events
}

fn read(rel: &str) -> String {
    std::fs::read_to_string(crate::common::repo_root().join(rel)).expect(rel)
}

/// Each kind's reading off the holdout record, in the record's kind
/// order: a false site counts as an event with a strict-false site (an
/// upper bound — two in one event would count once).
fn cancel_readings(record: &Value) -> Vec<(String, Reading)> {
    let kinds = record["kinds"].as_array().expect("kinds");
    kinds
        .iter()
        .map(|k| {
            let name = k.as_str().expect("a kind name");
            let row = &record["record"][name];
            let n = |key: &str| row[key].as_u64().unwrap_or_else(|| panic!("{name}.{key}"));
            let reading = Reading {
                trues: n("true"),
                events: n("events"),
                falses: n("sites") - n("true"),
            };
            (name.to_owned(), reading)
        })
        .collect()
}

/// A book's table row as its trimmed cells (the leading empty cell
/// kept, so the first column is cell 1).
fn cells(row: &str) -> Vec<&str> {
    row.split('|').map(str::trim).collect()
}

/// The leading integer of a cell (`8,647` reads 8647; `4 / 852 = …`
/// reads 4).
fn lead(cell: &str) -> u64 {
    let n: String = cell
        .chars()
        .take_while(|c| c.is_ascii_digit() || *c == ',')
        .collect();
    n.replace(',', "")
        .parse()
        .unwrap_or_else(|_| panic!("no integer in {cell:?}"))
}

/// The tombstone record: the latest self-repository round's row and the
/// requests tail's (events, hit commits, strict false), summed — a hit
/// that is no strict false is a true site.
fn tombstone_reading(book: &str) -> Reading {
    // the rows of the reading table: events, hits and strict false are
    // numbers (the corpus table above it names a fetch command instead)
    let digit = |c: Option<&&str>| c.is_some_and(|c| c.starts_with(|ch: char| ch.is_ascii_digit()));
    let numbered = |l: &&str| (2..=4).all(|i| digit(cells(l).get(i)));
    let rows: Vec<&str> = book
        .lines()
        .filter(|l| l.starts_with("| "))
        .filter(numbered)
        .collect();
    let self_row = rows
        .iter()
        .rfind(|l| l.starts_with("| CodeEraser 自仓全史（**第"))
        .expect("a self-repository round");
    assert!(
        self_row.contains(SELF_ROUND),
        "the latest self row is not {SELF_ROUND}: {self_row}"
    );
    let tail = rows
        .iter()
        .find(|l| l.starts_with("| requests 尾段"))
        .expect("the requests tail");
    let of = |row: &str| {
        let c = cells(row);
        let (events, hits, falses) = (lead(c[2]), lead(c[3]), lead(c[4]));
        Reading {
            trues: hits - falses,
            events,
            falses,
        }
    };
    let (a, b) = (of(self_row), of(tail));
    Reading {
        trues: a.trues + b.trues,
        events: a.events + b.events,
        falses: a.falses + b.falses,
    }
}

/// The instruction rows of the residue book (`| 指令来源…`): their
/// instruction sites, each a row with no true site to argue a tier.
fn instruction_sites(book: &str) -> Vec<u64> {
    let rows = book.lines().filter(|l| l.starts_with("| 指令来源"));
    rows.map(|l| lead(cells(l)[3])).collect()
}

#[test]
fn the_factory_table_is_what_the_records_allow() {
    let factory = &codeeraser::tables::get().factory;
    let record: Value = serde_json::from_str(&read(HOLDOUT)).expect("the holdout parses");
    let want: Vec<(String, &str)> = cancel_readings(&record)
        .into_iter()
        .map(|(name, r)| (name, if allows(r) { "deny" } else { "off" }))
        .collect();
    let got: Vec<(String, &str)> = (factory.cancel.kinds.iter())
        .map(|(name, tier)| (name.to_string(), *tier))
        .collect();
    assert_eq!(got, want, "the cancel kinds' factory tiers");
    let tomb = tombstone_reading(&read(TOMBSTONE_BOOK));
    assert!(allows(tomb), "{tomb:?}");
    assert_eq!(factory.tombstone.tier, "deny");
    let instructed = instruction_sites(&read(RESIDUE_BOOK));
    assert!(
        !instructed.is_empty() && instructed.iter().all(|&n| n == 0),
        "{instructed:?}"
    );
    assert_eq!(factory.tombstone.instructed_cap, "warn");
    assert_eq!((factory.cancel.budget, factory.tombstone.budget), (0, 0));
}

/// Flipping one row of a copy of a record flips that row's verdict.
#[test]
fn a_flipped_record_row_flips_the_verdict() {
    let record: Value = serde_json::from_str(&read(HOLDOUT)).expect("the holdout parses");
    let verdicts = |r: &Value| -> Vec<bool> {
        cancel_readings(r)
            .into_iter()
            .map(|(_, x)| allows(x))
            .collect()
    };
    let base = verdicts(&record);
    let flips: [(&str, &str, u64); 4] = [
        ("commented", "true", 0),
        ("overridden", "events", 399),
        ("switched", "true", 1),
        ("commented", "sites", 73 + 87),
    ];
    for (kind, key, value) in flips {
        let mut copy = record.clone();
        copy["record"][kind][key] = value.into();
        if (kind, key) == ("switched", "true") {
            copy["record"][kind]["sites"] = 1.into();
        }
        assert_ne!(
            verdicts(&copy),
            base,
            "{kind}.{key} = {value} flips nothing"
        );
    }
    let tomb = tombstone_reading(&read(TOMBSTONE_BOOK));
    assert!(!allows(Reading {
        falses: tomb.events / 100 + 1,
        ..tomb
    }));
    assert!(!allows(Reading { trues: 0, ..tomb }));
    let edited = read(RESIDUE_BOOK).replace("| 0 | 不足 400", "| 7 | 不足 400");
    assert!(instruction_sites(&edited).iter().any(|&n| n > 0));
}
