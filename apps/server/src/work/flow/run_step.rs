use std::sync::Arc;

use tokio::sync::watch;

use super::take_step::take_step;
use super::work_tools::WorkTools;
use crate::work::flow::settle_error::settle_error;
use crate::work::repository::constants::SHARED_FOLDER;
use crate::work::steps::step_order::StepOrder;
use crate::work::tasks::task_state::TaskState;

/// Takes a task one step on, and leaves it ready for the next, whatever happened.
pub async fn run_step(tools: &Arc<WorkTools>, task_id: i64, orders: watch::Receiver<StepOrder>) {
    if let Err(error) = take_step(tools, task_id, orders).await {
        tracing::warn!(task_id, %error, "a step of the office's work didn't end well");
        let now = tools.clock.now();
        if let Err(error) = tools.change_running(task_id, |task| settle_error(task, error, now)) {
            tracing::error!(task_id, %error, "a step's end can't be kept");
        }
    }
    if let Err(error) = remove_cancelled_clone(tools, task_id) {
        tracing::warn!(task_id, error, "a cancelled task's folder can't be removed");
    }
}

/// The shared folder may be another task's already, and is emptied for the next one anyway.
fn remove_cancelled_clone(tools: &WorkTools, task_id: i64) -> Result<(), String> {
    let task = tools.store.task(task_id).map_err(|error| error.to_string())?;
    let Some(task) = task.filter(|task| task.state == TaskState::Cancelled) else {
        return Ok(());
    };
    let (Some(repository), Some(clone)) = (tools.repositories.get(&task.project), &task.clone) else {
        return Ok(());
    };

    if repository.find_clone(SHARED_FOLDER).as_ref() == Some(clone) {
        return Ok(());
    }

    repository.remove_clone(clone).map_err(|error| error.to_string())
}
