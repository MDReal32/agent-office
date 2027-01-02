use super::describe_limit::describe_limit;
use crate::work::service::work_service::WorkService;

/// What still holds a project's work up once it was resumed, or nothing.
pub fn describe_wait(work: &WorkService, project: &str) -> rusqlite::Result<String> {
    if work.is_paused()? {
        return Ok(" But the whole office is still paused. Say “resume” to wake us up.".to_owned());
    }
    if work.project_queues()?.is_paused(project) {
        return Ok(format!(
            " But {project} is still on hold. Say “{project}: resume” to go on with it."
        ));
    }

    Ok(describe_limit(work).to_owned())
}
