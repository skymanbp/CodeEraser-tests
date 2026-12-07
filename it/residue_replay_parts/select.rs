//! Which sessions a leg walks (REVIEW2 §4). `CE_RESIDUE_EXCLUDE` =
//! comma-separated substrings: a session whose project folder name (the
//! directory holding its top-level record) contains one of them,
//! case-insensitively, is skipped — both legs. `CE_RESIDUE_QUIET_MINUTES`
//! (the sample leg only; default 60): a session whose top-level record
//! or any subagent record was modified within that many minutes is
//! skipped — a half-written session is never sampled. Ordinals stay the
//! position in the newest-first list before either filter.

use std::path::Path;
use std::time::{Duration, SystemTime};

/// The sample leg's quiet window when the variable is unset, minutes.
pub const QUIET_DEFAULT: u64 = 60;

pub struct Select {
    exclude: Vec<String>,
    quiet: Option<Duration>,
}

impl Select {
    /// The filters from the environment; `quiet` = whether this leg
    /// reads the quiet window at all.
    pub fn from_env(quiet: bool) -> Self {
        let exclude = std::env::var("CE_RESIDUE_EXCLUDE")
            .unwrap_or_default()
            .split(',')
            .map(|s| s.trim().to_lowercase())
            .filter(|s| !s.is_empty())
            .collect();
        let minutes = std::env::var("CE_RESIDUE_QUIET_MINUTES")
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or(QUIET_DEFAULT);
        Self {
            exclude,
            quiet: quiet.then(|| Duration::from_secs(minutes * 60)),
        }
    }

    /// The record's project folder names an excluded substring.
    pub fn excluded(&self, record: &Path) -> bool {
        let folder = record
            .parent()
            .and_then(Path::file_name)
            .map(|n| n.to_string_lossy().to_lowercase())
            .unwrap_or_default();
        self.exclude.iter().any(|x| folder.contains(x.as_str()))
    }

    /// Some record of the session was modified inside the quiet window.
    pub fn live(&self, record: &Path) -> bool {
        let Some(quiet) = self.quiet else {
            return false;
        };
        // a modification time in the future counts as recent
        let recent = |p: &Path| {
            std::fs::metadata(p)
                .and_then(|m| m.modified())
                .ok()
                .is_some_and(|t| {
                    SystemTime::now()
                        .duration_since(t)
                        .ok()
                        .is_none_or(|age| age < quiet)
                })
        };
        recent(record)
            || super::merge::subagent_records(record)
                .iter()
                .any(|p| recent(p))
    }
}
