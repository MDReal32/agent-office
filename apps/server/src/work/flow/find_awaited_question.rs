use super::step_error::StepError;
use super::work_tools::WorkTools;
use crate::work::talk::constants::NO_OPEN_QUESTION;

/// The question an agent ended its step for, which may have been closed while it still worked. To wait
/// for nothing is a failure, or the agent would be brought back at once, again and again.
pub fn find_awaited_question(tools: &WorkTools, task_id: i64, started_at: i64) -> Result<i64, StepError> {
    tools
        .talk
        .last_question(task_id)?
        .filter(|question| question.closed_at.is_none_or(|closed_at| closed_at >= started_at))
        .map(|question| question.id)
        .ok_or_else(|| StepError::Agent(vec![format!("You ended with `waiting`. {NO_OPEN_QUESTION}")]))
}
