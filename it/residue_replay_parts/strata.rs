//! The sample's strata and the deterministic choice (BRIEF2, REVIEW3):
//! strata in order; inside a stratum, events in ascending rank; an event
//! is skipped when an earlier stratum took it or when its session already
//! has `CAP[s]` events in this stratum; a stratum stops at `K[s]`. The
//! choice runs over pass 1's whole candidate list — `(rank, filter bits,
//! session)` per population event, a few bytes each — so nothing is
//! bounded early and the per-session cap sees every event.

use std::collections::{BTreeMap, BTreeSet};

/// Strata in fill order; stratum `s > 0` is filter bit `s - 1`
/// (filters::FILTERS).
pub const STRATA: [&str; 8] = [
    "random",
    "neg",
    "told",
    "commented",
    "shell",
    "switched",
    "overridden",
    "inverse",
];
/// How many events each stratum takes.
pub const K: [usize; 8] = [200, 40, 40, 40, 40, 40, 40, 40];
/// How many of a stratum's events one session may give.
pub const CAP: [usize; 8] = [10, 5, 5, 5, 5, 5, 5, 5];

/// One population event as pass 1 keeps it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Cand {
    pub rank: u64,
    pub bits: u8,
    pub session: usize,
}

/// Whether stratum `s` admits an event with these filter bits.
pub fn admits(s: usize, bits: u8) -> bool {
    s == 0 || bits & (1 << (s - 1)) != 0
}

/// The choice: per stratum, the chosen candidates in ascending rank,
/// under `k` and `cap` (the leg passes K and CAP; tests pass their own).
pub fn choose(cands: &[Cand], k: &[usize], cap: &[usize]) -> Vec<Vec<Cand>> {
    let mut sorted = cands.to_vec();
    sorted.sort_unstable();
    let mut taken = BTreeSet::new();
    let mut out = Vec::new();
    for (s, (&k, &cap)) in k.iter().zip(cap).enumerate() {
        let mut per: BTreeMap<usize, usize> = BTreeMap::new();
        let mut pick = Vec::new();
        for c in sorted.iter().filter(|c| admits(s, c.bits)) {
            if pick.len() == k {
                break;
            }
            let n = per.entry(c.session).or_default();
            if *n < cap && !taken.contains(&c.rank) {
                *n += 1;
                taken.insert(c.rank);
                pick.push(*c);
            }
        }
        out.push(pick);
    }
    out
}
