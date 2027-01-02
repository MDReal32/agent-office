use serde::Deserialize;

/// A subagent's task starting. `ambient` tasks are Claude Code's own, not an agent's.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct TaskStarted {
    pub task_id: String,
    pub tool_use_id: Option<String>,
    pub description: String,
    pub subagent_type: Option<String>,
    pub prompt: Option<String>,
    #[serde(default)]
    pub ambient: bool,
}
