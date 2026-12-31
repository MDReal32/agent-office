use serde::Deserialize;

use super::content_block::ContentBlock;

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct AssistantReply {
    /// The model that wrote it, or a name in angle brackets for what Claude Code wrote itself.
    pub model: Option<String>,
    pub content: Vec<ContentBlock>,
}
