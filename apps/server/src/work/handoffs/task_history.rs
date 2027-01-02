use super::handoff::Handoff;
use super::handoff_summary::HandoffSummary;

/// What a new run reads of the runs before it: the summaries, then the handoffs after them.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TaskHistory {
    pub summaries: Vec<HandoffSummary>,
    pub handoffs: Vec<Handoff>,
}

impl TaskHistory {
    pub fn is_empty(&self) -> bool {
        self.summaries.is_empty() && self.handoffs.is_empty()
    }

    /// The number of the first run that no summary stands for.
    pub fn first_open_run(&self) -> usize {
        self.summaries.last().map_or(1, |summary| summary.last_run + 1)
    }
}
