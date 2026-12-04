use crate::claude::messages::task_status::TaskStatus;
use crate::events::work_finished_status::WorkFinishedStatus;

pub fn to_work_finished_status(status: TaskStatus) -> WorkFinishedStatus {
    match status {
        TaskStatus::Completed => WorkFinishedStatus::Completed,
        TaskStatus::Failed => WorkFinishedStatus::Failed,
        TaskStatus::Stopped => WorkFinishedStatus::Stopped,
    }
}
