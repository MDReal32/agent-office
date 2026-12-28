use serde::Serialize;

use super::brief_study_step::BriefStudyStep;

/// Whether the office is studying a repository's company now, and why the last study failed if it did.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(tag = "status", rename_all = "lowercase")]
pub enum BriefStudy {
    #[default]
    Idle,
    /// Another repository's study runs, or the plan's usage lets none start. The brief can still be
    /// changed.
    Waiting,
    Running {
        step: BriefStudyStep,
    },
    Failed {
        reason: String,
    },
}
