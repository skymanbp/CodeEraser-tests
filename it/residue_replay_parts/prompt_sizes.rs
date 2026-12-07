//! Prompt sizes (first run in plan v2.36 step 4): the prompts of the
//! transcripts by
//! their size in sentences — as `instruct::sentences` counts them, fenced
//! code excluded — and what the reading (no index) yields in each size:
//! frames, names of a binding shape. Printed before and after the long-
//! prompt rule, by the same instrument.

use super::instruct::NoIndex;
use super::round::bind_shapes;
use codeeraser::tombstone::Policy;
use codeeraser::tombstone::instruct::{read, sentences};

/// The size buckets, in sentences.
pub const SIZES: [&str; 4] = ["1-3", "4-12", "13-40", ">40"];

fn bucket(n: usize) -> usize {
    match n {
        0..=3 => 0,
        4..=12 => 1,
        13..=40 => 2,
        _ => 3,
    }
}

/// Per size bucket: prompts, frames, binding-shaped names.
#[derive(Default)]
pub struct Sizes {
    pub prompts: [usize; 4],
    pub frames: [usize; 4],
    pub bindable: [usize; 4],
}

impl Sizes {
    pub fn add(&mut self, text: &str) {
        let b = bucket(sentences(text).0.len());
        let r = read(text, &Policy::default(), &NoIndex);
        self.prompts[b] += 1;
        self.frames[b] += r.frames;
        self.bindable[b] += r
            .names
            .iter()
            .filter(|n| n.shapes & bind_shapes() != 0)
            .count();
    }

    pub fn print(&self) {
        for (i, size) in SIZES.iter().enumerate() {
            println!(
                "  prompts of {size} sentences {}: frames {}, binding-shaped names {}",
                self.prompts[i], self.frames[i], self.bindable[i]
            );
        }
    }
}
