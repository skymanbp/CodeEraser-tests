//! The residue replay's parts (it/residue_replay.rs): `stream` reads
//! one Claude Code record into its prompt / edit stream, `merge` joins
//! a session's top-level record and its subagent records into one
//! stream by timestamp, `union` mirrors the PreToolUse leg's session
//! union, `judge` runs the shipped tombstone rule over each edit and
//! `tally` keeps the transcripts leg's counts — the only thing it prints
//! — and writes per-site detail to the private file `CE_RESIDUE_OUT`
//! names, never to stdout; `select` decides which sessions a leg walks.
//! The sample leg: `sample` walks the same stream and union, `filters`
//! and `told` (word lists in `words`) mark candidates, `strata` makes
//! the capped deterministic choice, `sample_write` is pass 2 (the
//! chosen sessions' records and prompts). The instruction leg
//! (it/residue_instruct_replay.rs): `instruct` walks and counts. The
//! first round of step 3 (it/residue_round_replay.rs): `round` measures
//! every edit with the session's instruction binding set and judges it.
//! The step-4 instruments: `sample_recall`, `frame_trace` with
//! `binding_counts` and `prompt_sizes`, `evidence_cells` with
//! `negation_reach` and `mark_candidates`. The step-5 instrument
//! (it/residue_cancel_replay.rs): `cancel`, the cancel family's tally,
//! with step 6's cells for kinds 1-3 in `cancel_six`.

pub mod binding_counts;
pub mod cancel;
pub mod cancel_six;
pub mod evidence_cells;
pub mod filters;
pub mod frame_trace;
pub mod instruct;
pub mod judge;
pub mod mark_candidates;
pub mod merge;
pub mod negation_reach;
pub mod prompt_sizes;
pub mod round;
pub mod round_extra;
pub mod run;
pub mod sample;
pub mod sample_recall;
pub mod sample_write;
pub mod select;
pub mod strata;
pub mod stream;
pub mod tally;
pub mod told;
pub mod union;
pub mod words;
