use super::work_tools::WorkTools;
use crate::work::tasks::task_state::TaskState;

/// Whether a task that is under way has since been given another it must wait for.
pub fn has_open_dependency(tools: &WorkTools, task_id: i64) -> rusqlite::Result<bool> {
    let tasks = tools.store.tasks()?;
    let needed = tasks
        .iter()
        .find(|task| task.id == task_id)
        .map(|task| task.depends_on.as_slice())
        .unwrap_or_default();

    Ok(tasks
        .iter()
        .any(|task| needed.contains(&task.id) && task.state != TaskState::Done))
}
