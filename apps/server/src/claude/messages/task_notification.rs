use serde::Deserialize;

use super::task_status::TaskStatus;
use super::task_usage::TaskUsage;

/// A subagent's task ending, with what it handed back.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct TaskNotification {
    pub task_id: String,
    pub status: TaskStatus,
    pub summary: String,
    pub usage: Option<TaskUsage>,
    pub session_id: String,
}
