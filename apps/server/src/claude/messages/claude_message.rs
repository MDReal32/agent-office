use serde::Deserialize;

use super::assistant_message::AssistantMessage;
use super::rate_limit_event::RateLimitEvent;
use super::result_message::ResultMessage;
use super::stream_event_message::StreamEventMessage;
use super::system_message::SystemMessage;

/// One message of a session's output that is no control message. Kinds the office doesn't
/// read are `Other`.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ClaudeMessage {
    Assistant(AssistantMessage),
    StreamEvent(StreamEventMessage),
    Result(ResultMessage),
    System(SystemMessage),
    RateLimitEvent(RateLimitEvent),
    #[serde(other)]
    Other,
}
