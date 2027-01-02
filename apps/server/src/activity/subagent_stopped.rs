use serde::Deserialize;

/// A subagent stopping always names itself; Claude Code's own internal agents stop with an empty
/// `agent_type`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct SubagentStopped {
    pub session_id: String,
    pub agent_id: String,
    pub agent_type: String,
    pub last_assistant_message: Option<String>,
}
