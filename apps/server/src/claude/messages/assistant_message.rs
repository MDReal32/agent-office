use serde::Deserialize;

use super::assistant_reply::AssistantReply;
use crate::claude::constants::RATE_LIMIT_ERROR;

/// `parent_tool_use_id` is the Agent tool call of the subagent that wrote it, None for the session's
/// own main thread. `error` names what Claude Code wrote it in place of a reply for, such as `rate_limit`.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct AssistantMessage {
    pub message: AssistantReply,
    pub parent_tool_use_id: Option<String>,
    pub error: Option<String>,
}

impl AssistantMessage {
    /// The model that wrote it, None for what Claude Code wrote in its place.
    pub fn model(&self) -> Option<&str> {
        self.message.model.as_deref().filter(|model| !model.starts_with('<'))
    }

    /// Whether the model's limit is reached, or the plan has no credit for it.
    pub fn is_rate_limited(&self) -> bool {
        self.error.as_deref() == Some(RATE_LIMIT_ERROR)
    }
}
