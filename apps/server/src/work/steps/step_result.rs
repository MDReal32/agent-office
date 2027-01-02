use super::step_ending::StepEnding;
use crate::work::tasks::step_note::StepNote;

/// How a run went, and what its agent leaves for the next one.
#[derive(Debug, Clone, PartialEq)]
pub struct StepResult {
    pub ending: StepEnding,
    pub note: Option<StepNote>,
    /// Whether the agent was there at all.
    pub has_begun: bool,
    /// What it cost as far as Claude Code said, in dollars.
    pub cost_usd: f64,
}
