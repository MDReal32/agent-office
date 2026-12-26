use super::work_tools::WorkTools;
use crate::work::talk::speaker::Speaker;
use crate::work::talk::talk_message::TalkMessage;
use crate::work::tasks::work_task::WorkTask;

/// Closes the question of an agent that finished its step without doing so, even when it was reminded.
pub fn close_left_question(tools: &WorkTools, task: &WorkTask) -> rusqlite::Result<()> {
    let Some(question) = tools.talk.open_question(task.id)? else {
        return Ok(());
    };

    tools.talk.close(
        &question,
        TalkMessage::new(
            task.feature_id,
            Speaker::of(task.phase),
            "I got on without an answer, so this is closed.",
        ),
    )
}
