use serde::Deserialize;

use super::assistant_reply::AssistantReply;

/// `parent_tool_use_id` is the Agent tool call of the subagent that wrote it, None for the session's
/// own main thread.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct AssistantMessage {
    pub message: AssistantReply,
    pub parent_tool_use_id: Option<String>,
}
