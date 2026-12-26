use std::path::Path;

use super::step_error::StepError;
use super::work_tools::WorkTools;
use crate::work::repository::project_repository::ProjectRepository;
use crate::work::tasks::step_note::StepNote;
use crate::work::tasks::task_state::TaskState;
use crate::work::tasks::work_task::WorkTask;

/// Keeps a step that was stopped so it can go on: what lies in its folder is committed by the office,
/// whatever the agent did, and its note is kept, or one the office writes itself.
pub async fn interrupt_step(
    tools: &WorkTools,
    repository: &ProjectRepository,
    task: &WorkTask,
    clone: Option<&Path>,
    note: Option<StepNote>,
    waits_for_question: Option<i64>,
) -> Result<(), StepError> {
    let kept = match clone.filter(|clone| clone.join(".git").exists()) {
        Some(clone) => Some(
            repository
                .commit_leftovers(clone, &format!("chore: save the work on {}", task.title))
                .await?,
        ),
        None => None,
    };
    let note = note.or_else(|| kept.map(write_note)).or_else(|| task.note.clone());
    tools.change_running(task.id, |task| {
        task.state = TaskState::Interrupted;
        task.waits_until = None;
        task.waits_for_question = waits_for_question;
        task.note = note;
    })?;

    Ok(())
}

fn write_note(commit: String) -> StepNote {
    StepNote {
        done: format!("The step was stopped before its agent left a note. All its folder held is in commit {commit}."),
        next: "Look at `git log` and at what the last commits changed, and go on from there.".to_owned(),
        failed_attempts: "Not known.".to_owned(),
    }
}
