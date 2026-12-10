//! The executor of the audit novelty ledger (plan v2.36 step 7):
//! contracts/eval/audit-novel-v1.json holds one row of integers per
//! corpus, written by the history instrument (audit_novel_replay.rs);
//! this leg recomputes every derived number from the raw counts, holds
//! the counts to the order they nest in, and requires the page section
//! (docs/FPR-REPLAY.md) to carry the table the rows render. A ledger
//! nothing executes is a sentence; this is its reader.

use crate::common::ledger::{closes, count, table};
use crate::common::repo_root;
use crate::common::stats::rate_ppm;
use codeeraser::audit::novel::NOVEL_WORK;
use codeeraser::audit::verdict::Verdict;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

pub const FROZEN: &str = "contracts/eval/audit-novel-v1.json";

/// One corpus's tally: every event, the ones whose change the audit
/// read, the ones it could not judge, the convicted blocks, and of
/// those the novel ones where the counts could be read.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Row {
    pub name: String,
    pub tip: String,
    pub limit: Option<usize>,
    pub events: u64,
    pub read: u64,
    pub degraded: u64,
    pub convicted_events: u64,
    pub convicted_blocks: u64,
    pub unread_events: u64,
    pub measured_blocks: u64,
    pub novel_blocks: u64,
    pub novel_events: u64,
    pub novel_ppm: u64,
    /// The largest token-comparison work one event's count was going
    /// to cost (`Verdict::work`), held under NOVEL_WORK by the gate.
    pub max_work: u64,
}

impl Row {
    pub fn new(name: &str, tip: &str, limit: Option<usize>) -> Row {
        Row {
            name: name.into(),
            tip: tip.into(),
            limit,
            ..Row::default()
        }
    }

    /// One event's answer (`verdict::stop`): None = git could not
    /// answer, a None verdict = the audit degraded; an unread novel
    /// count is tallied by the reason's first word.
    pub fn add(
        &mut self,
        got: Option<(usize, Option<Verdict>)>,
        why: &mut BTreeMap<String, usize>,
    ) {
        self.events += 1;
        let Some((changed, verdict)) = got else {
            self.degraded += 1;
            return;
        };
        if changed == 0 {
            return;
        }
        self.read += 1;
        let Some(v) = verdict else {
            self.degraded += 1;
            return;
        };
        self.max_work = self.max_work.max(v.work);
        if v.dups == 0 {
            return;
        }
        self.convicted_events += 1;
        self.convicted_blocks += v.dups as u64;
        match v.novel {
            Ok(n) => {
                self.measured_blocks += v.dups as u64;
                self.novel_blocks += n as u64;
                self.novel_events += u64::from(n > 0);
            }
            Err(e) => {
                self.unread_events += 1;
                let key = e.words().split(':').next().unwrap_or_default().to_string();
                *why.entry(key).or_default() += 1;
            }
        }
        self.novel_ppm = rate_ppm(self.novel_blocks as usize, self.measured_blocks as usize);
    }
}

fn frozen() -> Vec<Value> {
    let text = std::fs::read_to_string(repo_root().join(FROZEN)).expect("the frozen ledger");
    let doc: Value = serde_json::from_str(&text).expect("ledger json");
    assert_eq!(doc["schema"], "ce.audit-novel/1");
    doc["corpora"].as_array().expect("corpora").clone()
}

#[test]
fn every_row_closes_and_its_counts_nest() {
    let rows = frozen();
    let names: Vec<&str> = rows
        .iter()
        .map(|c| c["name"].as_str().unwrap_or("?"))
        .collect();
    let want: Vec<&str> = crate::audit_novel_replay::WINDOWS
        .iter()
        .map(|w| w.0)
        .collect();
    assert_eq!(names, want, "one row per corpus, in ledger order");
    for c in &rows {
        let n = |k| count(c, k);
        let ppm = rate_ppm(n("novel_blocks") as usize, n("measured_blocks") as usize);
        closes(c, &[("novel_ppm", ppm)]);
        assert!(
            n("max_work") <= NOVEL_WORK,
            "{}: an event reached the work bound",
            c["name"]
        );
        if let Some(limit) = c["limit"].as_u64() {
            assert_eq!(n("events"), limit, "{}: one event per commit", c["name"]);
        }
        // each "small <= big", the order the counts nest in
        let nested = "read <= events; degraded <= events; convicted_events <= read; \
                      unread_events <= convicted_events; convicted_events <= convicted_blocks; \
                      measured_blocks <= convicted_blocks; novel_blocks <= measured_blocks; \
                      novel_events <= novel_blocks; novel_events <= convicted_events";
        for pair in nested.split("; ") {
            let (small, big) = pair.split_once(" <= ").expect("small <= big");
            assert!(n(small) <= n(big), "{}: {small} > {big}", c["name"]);
        }
    }
}

/// The page carries the table the frozen rows render, cell for cell.
#[test]
fn the_page_carries_the_table_the_rows_render() {
    let header = "| 语料 | 事件 | 读到改动 | 降级 | 有判定块的事件 | 判定块 | 计数读不到的事件 | 计到的判定块 | 新引入的块 | 有新引入块的事件 | 新引入占比 | 最大扫描量 |\n\
                  |---|---|---|---|---|---|---|---|---|---|---|---|\n";
    let lead = |c: &Value| {
        let tip = c["tip"].as_str().unwrap_or("?");
        format!(
            "{} @ {}",
            c["name"].as_str().unwrap_or("?"),
            &tip[..8.min(tip.len())]
        )
    };
    let spec = "events read degraded convicted_events convicted_blocks unread_events \
                measured_blocks novel_blocks novel_events %novel_ppm max_work";
    let want = table(header, lead, spec, &frozen());
    let page = std::fs::read_to_string(repo_root().join("docs/FPR-REPLAY.md")).expect("page");
    assert!(
        page.replace("\r\n", "\n").contains(&want),
        "docs/FPR-REPLAY.md must carry the ledger's table:\n{want}"
    );
}
