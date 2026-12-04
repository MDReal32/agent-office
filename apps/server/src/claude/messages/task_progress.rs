use serde::Deserialize;

use super::task_usage::TaskUsage;

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct TaskProgress {
    pub task_id: String,
    pub usage: TaskUsage,
    pub last_tool_name: Option<String>,
    pub summary: Option<String>,
}
