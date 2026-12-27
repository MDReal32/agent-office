use crate::work::projects::constants::PROJECT_QUEUES;
use crate::work::projects::project_queues::ProjectQueues;
use crate::work::service::work_service::WorkService;

/// Holds one project's queue, whose agents save first. The others go on.
pub fn pause_project(work: &WorkService, project: &str) -> rusqlite::Result<String> {
    let mut is_new = false;
    work.tools
        .store
        .change_value(PROJECT_QUEUES, |queues: &mut ProjectQueues| {
            is_new = queues.set_paused(project, true);
        })?;
    if !is_new {
        return Ok(format!("{project} is on hold already."));
    }
    work.wake.notify_one();

    Ok(format!(
        "{project} is on hold. Whoever works on it saves first, and the other projects go on. Say “{project}: resume” when you want it back."
    ))
}
