use serde::Deserialize;

use super::content_block::ContentBlock;

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct AssistantReply {
    pub content: Vec<ContentBlock>,
}
