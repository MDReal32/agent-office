use serde::Deserialize;

/// Claude Code asking whether a tool call that needs a person's OK may run. `agent_id` names the
/// subagent's task that asked, and is None for the session's own main thread.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct ToolUseRequest {
    pub tool_name: String,
    pub input: serde_json::Value,
    pub agent_id: Option<String>,
    /// Why Claude Code asks, in its own words.
    pub decision_reason: Option<String>,
}
