use serde::{Deserialize, Serialize};

use super::summary_answer::SummaryAnswer;

/// A page that stands for several handoffs, which are kept.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HandoffSummary {
    pub first_run: usize,
    pub last_run: usize,
    /// The last handoff it stands for.
    pub last_handoff_id: i64,
    pub summary: SummaryAnswer,
}
