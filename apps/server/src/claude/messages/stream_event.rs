use serde::Deserialize;

use super::content_delta::ContentDelta;

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum StreamEvent {
    ContentBlockDelta {
        delta: ContentDelta,
    },
    #[serde(other)]
    Other,
}
