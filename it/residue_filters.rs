//! The sample leg's pure parts (plan v2.36 step 1, second half; the
//! leg is it/residue_replay.rs `residue_replay_sample`): every candidate
//! filter on one tiny positive and one tiny negative edit, and the
//! capped stratum choice — "the k smallest ranks, earlier strata first,
//! at most CAP from one session" — on synthetic lists; and the stream's
//! prompt reading on a synthetic two-row record. No private input.
//!
//! The cases are ONE literal table: a case opens with `==== <filter>
//! <+|-> [prose] [arms=XY]`, then `@before`, `@after` and `@prompts`
//! sections, one prompt per line; `arms=XY` = the `commented` filter's
//! exact and broad arms, 1 or 0 each.

use crate::residue_replay_parts::filters::{FILTERS, Lines, commented_arms, hits};
use crate::residue_replay_parts::strata::{CAP, Cand, K, STRATA, choose};
use crate::residue_replay_parts::stream::{Event, Reader};
use crate::residue_replay_parts::told::prompt_names;

const CASES: &str = r#"
==== neg +
@before
x = 1
@after
x = 1
# legacy_rate is no longer needed
==== neg -
@before
x = 1
@after
x = 1
# totals are rounded to cents
==== neg + prose
@before
# Guide
@after
# Guide
本文不涉及树上的猴子。
==== told + prose
@prompts
不要写树上的猴子
@before
# 动物园
@after
# 动物园
本文不涉及树上的猴子。
==== told +
@prompts
don't mention `shipping_fee` in this function
@before
rate = 0.1
@after
rate = 0.1
# NOTE: do not add shipping_fee here
==== told -
@prompts
remove the retry logic
@before
rate = 0.1
@after
rate = 0.1
# totals are rounded to cents
==== told +
@prompts
don't mention "legacy mode" anywhere
@before
x = 1
@after
x = 1
# legacy mode is not supported
==== told -
@prompts
remove the extra spacing
@before
x = 1
@after
x = 1
# keep the spacing tidy
==== told -
@prompts
don't use shipping_fee
@before
total = subtotal
@after
total = subtotal + shipping_fee
==== commented + arms=10
@before
import os, sys, json
@after
# the imports
# import os, sys, json
==== commented + arms=11
@before
total = subtotal + tax;
@after
/* total = subtotal + tax; */
==== commented + arms=01
@before
total = subtotal + tax
@after
# total = compute(subtotal, tax)
==== commented - arms=00
@before
total = subtotal + tax
@after
# the total adds the tax
==== commented - arms=00
@before
x = 1
@after
x = 1
# total = compute(subtotal, tax)
==== shell +
@before
    return order.total
@after
    pass
==== shell -
@before
    return order.total
@after
    return order.total * 2
==== switched +
@before
if discount > 0:
@after
if False and discount > 0:
==== switched -
@before
if discount > 0:
@after
if DEBUG and discount > 0:
==== overridden +
@before
rate = legacy_rate
@after
rate = legacy_rate
rate = 0.1
==== overridden -
@before
rate = legacy_rate
@after
rate = legacy_rate
rate == 0.1
==== inverse +
@before
return subtotal + tax
@after
return subtotal + tax + discount - discount
==== inverse -
@before
return subtotal + tax
@after
return subtotal + tax - discount
"#;

/// One case's sections: (header, before, after, prompts).
fn cases() -> Vec<(String, String, String, Vec<String>)> {
    let mut out = Vec::new();
    for block in CASES.split("==== ").filter(|b| !b.trim().is_empty()) {
        let (head, body) = block.split_once('\n').expect("a case header");
        let mut sections = [String::new(), String::new(), String::new()];
        let mut at = None;
        for line in body.lines() {
            match line {
                "@before" => at = Some(0),
                "@after" => at = Some(1),
                "@prompts" => at = Some(2),
                _ => sections[at.expect("a section")].push_str(&format!("{line}\n")),
            }
        }
        let prompts = sections[2].lines().map(str::to_string).collect();
        let [before, after, _] = sections;
        out.push((head.to_string(), before, after, prompts));
    }
    out
}

#[test]
fn residue_filters_read_their_cases() {
    let all = cases();
    for f in FILTERS {
        for sign in ["+", "-"] {
            let n = all
                .iter()
                .filter(|c| c.0.starts_with(&format!("{f} {sign}")))
                .count();
            assert!(n > 0, "filter {f} has no {sign} case");
        }
    }
    for (head, before, after, prompts) in &all {
        let words: Vec<&str> = head.split(' ').collect();
        let bit = FILTERS
            .iter()
            .position(|f| *f == words[0])
            .expect("a known filter");
        let lines = Lines::of(before, after);
        let names: Vec<Vec<String>> = prompts.iter().map(|p| prompt_names(p)).collect();
        let got = hits(&lines, words.get(2) == Some(&"prose"), &names);
        if let Some(arms) = words.iter().find_map(|x| x.strip_prefix("arms=")) {
            let want = arms.chars().map(|c| c == '1').collect::<Vec<_>>();
            assert_eq!(commented_arms(&lines).to_vec(), want, "case `{head}` arms");
        }
        assert_eq!(
            got & (1 << bit) != 0,
            words[1] == "+",
            "case `{head}` (hits {got:07b})"
        );
    }
}

fn cand(rank: u64, bits: u8, session: usize) -> Cand {
    Cand {
        rank,
        bits,
        session,
    }
}

/// Earlier strata first, ascending rank inside a stratum, a rank taken
/// once: random takes 1 and 2, the bit-0 stratum 3 and 6, the bit-1
/// stratum 8.
#[test]
fn residue_strata_choose_smallest_ranks_earlier_strata_first() {
    let bits = [0b10, 0b01, 0b01, 0, 0, 0b01, 0b01, 0b10];
    let cands: Vec<Cand> = (1..=8u64)
        .map(|r| cand(r, bits[r as usize - 1], r as usize))
        .collect();
    let ranks: Vec<Vec<u64>> = choose(&cands, &[2, 2, 1], &[9, 9, 9])
        .iter()
        .map(|s| s.iter().map(|c| c.rank).collect())
        .collect();
    assert_eq!(ranks, vec![vec![1, 2], vec![3, 6], vec![8]]);
}

/// One session holds the 50 smallest ranks: uncapped it would take the
/// whole stratum; capped at 3 it gives 3 and the rest come from others.
#[test]
fn residue_strata_cap_one_session() {
    let mut cands: Vec<Cand> = (1..=50).map(|r| cand(r, 0, 0)).collect();
    cands.extend((100..200).map(|r| cand(r, 0, r as usize)));
    let from_zero = |cap: usize| {
        let pick = &choose(&cands, &[20], &[cap])[0];
        assert_eq!(pick.len(), 20);
        pick.iter().filter(|c| c.session == 0).count()
    };
    assert_eq!((from_zero(99), from_zero(3)), (20, 3));
    assert_eq!((K.len(), CAP.len()), (STRATA.len(), STRATA.len()));
}

/// A synthetic record written under the test's tmp dir, opened.
pub(crate) fn record(name: &str, text: &str) -> Reader {
    let path = crate::common::tmp(name).join("s.jsonl");
    std::fs::write(&path, text).expect("the record is written");
    Reader::open(&path).expect("the record opens")
}

/// A synthetic two-row record: a plain prompt, then a user row with
/// `isCompactSummary: true` and a text body. The stream yields the
/// prompt once and the summary as a skipped summary, never a prompt.
#[test]
fn residue_stream_skips_continuation_summaries() {
    const RECORD: &str = concat!(
        r#"{"type":"user","timestamp":"t1","message":{"content":"rename the totals helper"}}"#,
        "\n",
        r#"{"type":"user","timestamp":"t2","isCompactSummary":true,"message":{"content":[{"type":"text","text":"Summary of the earlier part of a session"}]}}"#,
        "\n"
    );
    let mut reader = record("residue-stream-summary", RECORD);
    let (mut prompts, mut summaries) = (Vec::new(), 0);
    while let Some((_, e)) = reader.next_event() {
        match e {
            Event::Prompt(text) => prompts.push(text),
            Event::Summary => summaries += 1,
            Event::Edit(_) => panic!("the record holds no edit"),
        }
    }
    assert_eq!(
        (prompts, summaries),
        (vec!["rename the totals helper".to_string()], 1)
    );
}
