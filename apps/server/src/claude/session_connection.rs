use std::sync::Arc;

use tokio::sync::mpsc;

use super::agent_session::AgentSession;
use super::claude_error::ClaudeError;
use super::received_message::ReceivedMessage;

/// A started session and its output, which ends with the session: on an error when it failed.
pub struct SessionConnection {
    pub session: Arc<dyn AgentSession>,
    pub messages: mpsc::UnboundedReceiver<Result<ReceivedMessage, ClaudeError>>,
}
