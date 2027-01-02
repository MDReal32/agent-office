use super::constants::ANSWER_PATIENCE;
use crate::work::flow::work_tools::WorkTools;

/// Whether the owner has an answer to expect soon, also while the office only waits for them to finish
/// writing. What they wrote and the office can't answer for long promises nothing.
pub fn is_answer_coming(tools: &WorkTools) -> rusqlite::Result<bool> {
    let presence = &tools.presence;
    if presence.is_being_answered() {
        return Ok(true);
    }

    Ok(presence.wrote_within(tools.clock.now(), ANSWER_PATIENCE) && tools.store.has_unanswered()?)
}
