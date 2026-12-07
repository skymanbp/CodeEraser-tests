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

pub mod filters;
pub mod instruct;
pub mod judge;
pub mod merge;
pub mod round;
pub mod sample;
pub mod sample_write;
pub mod select;
pub mod strata;
pub mod stream;
pub mod tally;
pub mod told;
pub mod union;
pub mod words;
