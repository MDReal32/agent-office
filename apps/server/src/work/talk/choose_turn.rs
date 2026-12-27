use super::question::Question;
use super::speaker::Speaker;
use super::turn::Turn;
use crate::work::flow::work_tools::WorkTools;
use crate::work::projects::constants::PROJECT_QUEUES;
use crate::work::projects::project_queues::ProjectQueues;
use crate::work::tasks::feature::Feature;

/// Whose turn it is next: whoever was turned to first, then the coordinator for a question that got no
/// answer. Nobody has to speak about a feature that is
/// over, and a project the owner holds keeps its turns for later.
pub fn choose_turn(tools: &WorkTools) -> rusqlite::Result<Option<Turn>> {
    let store = &tools.talk.store;
    let queues: ProjectQueues = tools.store.value(PROJECT_QUEUES)?.unwrap_or_default();
    for message in store.due_messages()? {
        let (Some(speaker), Some(feature)) = (message.to, find_feature(tools, message.feature_id)?) else {
            store.change_message(message.id, |message| message.is_due = false)?;
            continue;
        };
        if queues.is_paused(&feature.project) {
            continue;
        }
        let question = match message.question_id {
            Some(id) => store.question(id)?,
            None => None,
        };

        return Ok(Some(Turn {
            feature,
            speaker,
            question,
            message: Some(message),
        }));
    }
    for question in store.questions()? {
        if !question.is_open() || !question.is_coordinator_due {
            continue;
        }
        let Some(feature) = find_feature(tools, question.feature_id)? else {
            store.change_question(question.id, pass_over)?;
            continue;
        };
        if queues.is_paused(&feature.project) {
            continue;
        }

        return Ok(Some(Turn {
            feature,
            speaker: Speaker::Coordinator,
            question: Some(question),
            message: None,
        }));
    }

    Ok(None)
}

fn find_feature(tools: &WorkTools, id: i64) -> rusqlite::Result<Option<Feature>> {
    Ok(tools.store.feature(id)?.filter(|feature| feature.state.is_unfinished()))
}

fn pass_over(question: &mut Question) {
    question.is_coordinator_due = false;
}
