use crate::work::flow::work_tools::WorkTools;

/// Whether a task waits for a word nobody has said yet, and time is what moves it on.
pub fn is_silence_counted(tools: &WorkTools) -> rusqlite::Result<bool> {
    let questions = tools.talk.store.questions()?;

    Ok(tools.store.tasks()?.iter().any(|task| {
        !task.state.is_over()
            && questions
                .iter()
                .any(|question| task.waits_for_question == Some(question.id) && !question.is_ready())
    }))
}
