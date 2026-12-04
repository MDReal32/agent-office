use super::messages::claude_message::ClaudeMessage;

/// A message of a session's output with the id of the session that sent it, which a new session gets
/// with its first message and a resumed one may change.
#[derive(Debug, Clone, PartialEq)]
pub struct ReceivedMessage {
    pub session_id: Option<String>,
    pub message: ClaudeMessage,
}
