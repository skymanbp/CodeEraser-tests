//! The cancel replay's cells for kinds 1 `switched`, 2 `overridden` and
//! 3 `inverse` (plan v2.36 step 6 part B; codes and ways in
//! CE.Cancel.Cost: the row's extra is the way). Every candidate is
//! counted, sites or not, by kind, way and code tokens; the sites by
//! kind and way, and those whose every kept line was only re-indented
//! (ruling A1); the near misses the measurement counts beside them.
//! Stdout gets the integers alone (`print`).

use codeeraser::cancel::{Measured, Row, leg};

/// Kinds 1-3's token buckets: below kind 1's floor (2), up to kind 2
/// way (n)'s floor (8), then two more.
const TOKENS: [u32; 3] = [2, 8, 16];

/// The ways of each kind, by extra: (g, u), (d, n), (a, c).
const WAYS: [[&str; 2]; 3] = [["g", "u"], ["d", "n"], ["a", "c"]];

/// What the cells hold.
#[derive(Default)]
pub struct Six {
    /// kind 1-3 x way x tokens {<2, 2-7, 8-15, 16+}
    pub candidates: [[[usize; 4]; 2]; 3],
    /// kind 1-3 x way
    pub sites: [[usize; 2]; 3],
    /// kind 1-3: sites whose every kept line is a re-indented one
    pub reindented: [usize; 3],
    /// guard_added, run_added, store_alone, redefined_before, decorated,
    /// literal_term, call_term, unevaluated, pair_apart, flow_unread,
    /// guard_carried, run_indirect, redefined_used, store_unread,
    /// bare_difference, constructor, raiser_kept, explained
    pub near: [usize; 18],
}

/// The row is one of kinds 1-3: its index 0-2.
pub fn slot(r: &Row) -> Option<usize> {
    (1..=3).contains(&r.kind).then(|| usize::from(r.kind) - 1)
}

fn way(r: &Row) -> usize {
    (r.extra & 1) as usize
}

impl Six {
    /// One pair's near misses.
    pub fn near_of(&mut self, m: &Measured) {
        let counts = [
            m.guard_added,
            m.run_added,
            m.store_alone,
            m.redefined_before,
            m.decorated,
            m.literal_term,
            m.call_term,
            m.unevaluated,
            m.pair_apart,
            m.flow_unread,
            m.guard_carried,
            m.run_indirect,
            m.redefined_used,
            m.store_unread,
            m.bare_difference,
            m.constructor,
            m.raiser_kept,
            m.explained,
        ];
        for (slot, n) in self.near.iter_mut().zip(counts) {
            *slot += n;
        }
    }

    /// One candidate's cell.
    pub fn cell(&mut self, r: &Row, k: usize) {
        let bucket = TOKENS.iter().filter(|&&e| r.tokens >= e).count();
        self.candidates[k][way(r)][bucket] += 1;
    }

    /// One site's cells.
    pub fn site(&mut self, r: &Row, k: usize) {
        self.sites[k][way(r)] += 1;
        self.reindented[k] += usize::from(r.reindented);
    }

    /// Sites of each kind, every way.
    pub fn by_kind(&self) -> [usize; 3] {
        self.sites.map(|w| w[0] + w[1])
    }
}

/// The cells' integers.
pub fn print(s: &Six) {
    for (k, ways) in WAYS.iter().enumerate() {
        let name = leg::kind_name(k as u8 + 1);
        for (w, way) in ways.iter().enumerate() {
            let c = s.candidates[k][w];
            println!(
                "  {name} ({way}): candidates tokens <2 / 2-7 / 8-15 / 16+ {} / {} / {} / {}; sites {}",
                c[0], c[1], c[2], c[3], s.sites[k][w]
            );
        }
        println!("  {name}: sites re-indented only {}", s.reindented[k]);
    }
    let n = s.near;
    println!(
        "  near misses: guard_added {}, run_added {}, store_alone {}, redefined_before {}, decorated {}, flow_unread {}",
        n[0], n[1], n[2], n[3], n[4], n[9]
    );
    println!(
        "  near misses: literal_term {}, call_term {}, unevaluated {}, pair_apart {}, guard_carried {}, run_indirect {}, redefined_used {}, store_unread {}",
        n[5], n[6], n[7], n[8], n[10], n[11], n[12], n[13]
    );
    println!(
        "  near misses: bare_difference {}, constructor {}, raiser_kept {}, explained {}",
        n[14], n[15], n[16], n[17]
    );
}
