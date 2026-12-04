use serde::Deserialize;

use super::stream_event::StreamEvent;

/// A piece of a reply as the API streams it.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct StreamEventMessage {
    pub event: StreamEvent,
    pub parent_tool_use_id: Option<String>,
}
