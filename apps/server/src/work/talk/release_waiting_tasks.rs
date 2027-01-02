use crate::work::flow::work_tools::WorkTools;
use crate::work::tasks::feature_state::FeatureState;
use crate::work::tasks::task_state::TaskState;

/// Lets every task go on whose question has something new for it, also one that was parked over it.
pub fn release_waiting_tasks(tools: &WorkTools) -> rusqlite::Result<()> {
    let questions = tools.talk.store.questions()?;
    for task in tools.store.tasks()? {
        let Some(question_id) = task.waits_for_question else {
            continue;
        };
        let is_waiting = questions
            .iter()
            .any(|question| question.id == question_id && !question.is_ready());
        if is_waiting {
            continue;
        }
        let was_parked = task.state == TaskState::Parked;
        tools.store.change_task(task.id, |task| {
            task.waits_for_question = None;
            if task.state == TaskState::Parked {
                task.state = TaskState::Interrupted;
                task.reason = None;
            }
        })?;
        if was_parked {
            tools.store.change_feature(task.feature_id, |feature| {
                if feature.state == FeatureState::Parked {
                    feature.state = FeatureState::Queued;
                    feature.reason = None;
                }
            })?;
        }
    }

    Ok(())
}
