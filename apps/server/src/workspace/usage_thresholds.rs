use serde::Deserialize;

use crate::work::usage::constants::NEW_JOBS_MARGIN;

/// From how much of the plan's fuller window, in percent, the office works with fewer agents, starts
/// nothing at all, and has the running ones save and pause.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(default, deny_unknown_fields, rename_all = "kebab-case")]
pub struct UsageThresholds {
    pub few_agents_from: u8,
    pub no_new_tasks_from: u8,
    pub pause_from: u8,
}

impl Default for UsageThresholds {
    fn default() -> Self {
        Self {
            few_agents_from: 70,
            no_new_tasks_from: 80,
            pause_from: 85,
        }
    }
}

impl UsageThresholds {
    /// From where on the office only finishes what it began.
    pub fn no_new_jobs_from(&self) -> u8 {
        self.no_new_tasks_from.saturating_sub(NEW_JOBS_MARGIN)
    }
}
