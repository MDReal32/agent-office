use super::ask_owner::ask_owner;
use crate::work::flow::work_tools::WorkTools;
use crate::work::projects::constants::PROJECT_QUEUES;
use crate::work::projects::project_queues::ProjectQueues;
use crate::work::tasks::task_state::TaskState;

/// Counts `seconds` more of silence for every question that waits for somebody. The coordinator speaks
/// up first. After much longer the owner is asked, once, and the task is put aside.
pub fn watch_silence(tools: &WorkTools, seconds: i64) -> rusqlite::Result<()> {
    let chat = &tools.config.owner_chat;
    let queues: ProjectQueues = tools.store.value(PROJECT_QUEUES)?.unwrap_or_default();
    for question in tools.talk.store.questions()? {
        if !question.is_open() || question.is_ready() {
            continue;
        }
        let task = tools.store.task(question.task_id)?;
        let Some(task) = task.filter(|task| !task.state.is_over() && !queues.is_paused(&task.project)) else {
            continue;
        };
        let is_awaited = task.waits_for_question == Some(question.id) && task.state != TaskState::Running;
        if question.has_answer && !is_awaited {
            continue;
        }
        let silent_for = question.silent_for + seconds;
        let speaks_up = !question.has_coordinator_spoken && silent_for >= chat.coordinator_answers_after_minutes * 60;
        let question = tools.talk.store.change_question(question.id, |question| {
            question.silent_for = silent_for;
            question.is_coordinator_due = speaks_up;
        })?;
        if speaks_up {
            tools.talk.moved.notify_one();
            continue;
        }
        let Some(question) = question.filter(|question| question.has_coordinator_spoken) else {
            continue;
        };
        if is_awaited && silent_for >= chat.owner_asked_after_minutes * 60 {
            ask_owner(tools, &question)?;
        }
    }

    Ok(())
}
