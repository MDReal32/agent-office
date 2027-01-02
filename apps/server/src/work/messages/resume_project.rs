use super::describe_wait::describe_wait;
use crate::work::projects::constants::PROJECT_QUEUES;
use crate::work::projects::project_queues::ProjectQueues;
use crate::work::service::work_service::WorkService;

/// Goes on with a project whose queue the owner held.
pub fn resume_project(work: &WorkService, project: &str) -> rusqlite::Result<String> {
    let mut was_paused = false;
    work.tools
        .store
        .change_value(PROJECT_QUEUES, |queues: &mut ProjectQueues| {
            was_paused = queues.set_paused(project, false);
        })?;
    let wait = describe_wait(work, project)?;
    if !was_paused {
        return Ok(format!("{project} isn't on hold.{wait}"));
    }
    work.wake.notify_one();

    Ok(format!("We're back on {project}.{wait}"))
}
