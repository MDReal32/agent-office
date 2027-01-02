use crate::work::flow::work_tools::WorkTools;
use crate::work::projects::constants::PROJECT_QUEUES;
use crate::work::projects::project_queues::ProjectQueues;

/// Whether a task waits for a word nobody has said yet, and time is what moves it on.
pub fn is_silence_counted(tools: &WorkTools) -> rusqlite::Result<bool> {
    let questions = tools.talk.store.questions()?;
    let queues: ProjectQueues = tools.store.value(PROJECT_QUEUES)?.unwrap_or_default();

    Ok(tools.store.tasks()?.iter().any(|task| {
        !task.state.is_over()
            && !queues.is_paused(&task.project)
            && questions
                .iter()
                .any(|question| task.waits_for_question == Some(question.id) && !question.is_ready())
    }))
}
