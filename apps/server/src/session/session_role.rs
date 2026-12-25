use crate::claude::effort_level::EffortLevel;

/// What a session's main thread is: an agent from the workspace's agent files, or Claude Code's own
/// with a model, what the office adds to its system prompt, and the settings it lays over the
/// project's.
#[derive(Debug, Clone, PartialEq)]
pub struct SessionRole {
    pub agent: Option<String>,
    pub model: Option<String>,
    pub backup_model: Option<String>,
    pub effort: Option<EffortLevel>,
    pub instructions: String,
    pub settings: Option<serde_json::Value>,
}
