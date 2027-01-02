use serde::Serialize;

use crate::work::tasks::task_phase::TaskPhase;
use crate::work::tasks::task_state::TaskState;
use crate::work::tasks::work_task::WorkTask;

/// One task as the page shows it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TaskOverview {
    pub id: i64,
    pub feature_id: i64,
    pub project: String,
    pub title: String,
    pub phase: TaskPhase,
    pub state: TaskState,
    pub reason: Option<String>,
    pub pull_request_url: Option<String>,
}

impl From<WorkTask> for TaskOverview {
    fn from(task: WorkTask) -> Self {
        Self {
            id: task.id,
            feature_id: task.feature_id,
            project: task.project,
            title: task.title,
            phase: task.phase,
            state: task.state,
            reason: task.reason,
            pull_request_url: task.pull_request_url,
        }
    }
}
