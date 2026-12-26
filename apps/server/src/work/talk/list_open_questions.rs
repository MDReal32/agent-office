use super::question::Question;
use crate::work::flow::work_tools::WorkTools;

/// The questions the agents haven't settled in features that go on.
pub fn list_open_questions(tools: &WorkTools) -> rusqlite::Result<Vec<Question>> {
    let features = tools.store.features()?;
    let mut questions = tools.talk.store.questions()?;
    questions.retain(|question| {
        question.is_open()
            && features
                .iter()
                .any(|feature| feature.id == question.feature_id && feature.state.is_unfinished())
    });

    Ok(questions)
}
