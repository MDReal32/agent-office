use serde::Serialize;

use super::brief_study_step::BriefStudyStep;

/// Whether the office is studying the company now, and why the last study failed if it did.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(tag = "status", rename_all = "lowercase")]
pub enum BriefStudy {
    #[default]
    Idle,
    Running {
        step: BriefStudyStep,
    },
    Failed {
        reason: String,
    },
}
