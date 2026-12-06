//! The residue replay's parts (it/residue_replay.rs): `stream` reads
//! one Claude Code record into its prompt / edit stream, `merge` joins
//! a session's top-level record and its subagent records into one
//! stream by timestamp, `judge` mirrors the PreToolUse leg's session union and runs the
//! shipped tombstone rule over each edit, `tally` keeps the counts —
//! the only thing the leg prints — and writes per-site detail to the
//! private file `CE_RESIDUE_OUT` names, never to stdout.

pub mod judge;
pub mod merge;
pub mod stream;
pub mod tally;
