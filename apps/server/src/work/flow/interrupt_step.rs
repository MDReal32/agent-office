use super::interruption::Interruption;
use super::name_step_folder::name_step_folder;
use super::step_error::StepError;
use super::work_tools::WorkTools;
use crate::work::handoffs::constants::STOPPED_WITHOUT_A_NOTE;
use crate::work::handoffs::handoff_ending::HandoffEnding;
use crate::work::handoffs::note_handoff::note_handoff;
use crate::work::repository::project_repository::ProjectRepository;
use crate::work::tasks::step_note::StepNote;
use crate::work::tasks::task_state::TaskState;
use crate::work::tasks::work_task::WorkTask;

/// Keeps a step that was stopped so it can go on: what lies in its folder is committed by the office,
/// whatever the agent did, and its note is handed to the next run, or one the office writes itself.
pub async fn interrupt_step(
    tools: &WorkTools,
    repository: &ProjectRepository,
    task: &WorkTask,
    interruption: Interruption,
) -> Result<(), StepError> {
    let kept = match interruption.clone.filter(|clone| clone.join(".git").exists()) {
        Some(clone) => repository
            .keep_work(&name_step_folder(task.id, task.phase), &clone, &task.title)
            .await
            .map(Some),
        None => Ok(None),
    };
    if interruption.has_begun {
        let commit = kept.as_ref().ok().cloned().flatten();
        note_handoff(
            tools,
            task,
            interruption.ending,
            interruption.note.unwrap_or_else(write_note),
            commit,
        )?;
    }
    kept?;
    tools.change_running(task.id, |task| {
        task.state = TaskState::Interrupted;
        task.waits_until = None;
        task.waits_for_question = interruption.waits_for_question;
        if interruption.ending == HandoffEnding::TimeUp {
            task.long_runs += 1;
        }
    })?;

    Ok(())
}

fn write_note() -> StepNote {
    StepNote {
        done: STOPPED_WITHOUT_A_NOTE.to_owned(),
        next: "Look at `git log` and at what the last commits changed, and go on from there.".to_owned(),
        failed_attempts: "Not known.".to_owned(),
    }
}
