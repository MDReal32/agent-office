use super::constants::QUESTION_TOPIC;
use super::question::Question;
use crate::work::flow::work_tools::WorkTools;
use crate::work::owner::owner_note::OwnerNote;
use crate::work::tasks::task_state::TaskState;

/// Puts a task aside whose question nobody could answer, and asks the owner unless they were asked
/// before.
pub fn ask_owner(tools: &WorkTools, question: &Question) -> rusqlite::Result<()> {
    tools.store.change_task(question.task_id, |task| {
        if task.waits_for_question == Some(question.id) && !task.state.is_over() {
            task.state = TaskState::Parked;
            task.reason = Some(format!("it waits for an answer: {}", question.text));
        }
    })?;
    if question.is_owner_asked {
        return Ok(());
    }
    if let Some(feature) = tools.store.feature(question.feature_id)? {
        tools.tell_owner(OwnerNote::question(
            &format!("{QUESTION_TOPIC}{}", question.id),
            format!(
                "We're stuck on one thing in “{}”, and none of us knows. {}\n\nWhat you say goes. That part waits for you, and the rest goes on.",
                feature.title, question.text
            ),
        )
        .about(&feature.project));
    }
    tools
        .talk
        .store
        .change_question(question.id, |question| question.is_owner_asked = true)?;

    Ok(())
}
