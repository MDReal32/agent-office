use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use futures_util::future::BoxFuture;
use serde_json::{Value, json};
use tokio::sync::mpsc;

use super::agent_session::AgentSession;
use super::claude_error::ClaudeError;
use super::constants::CONTROL_REQUEST;
use super::pending_control_requests::PendingControlRequests;

/// Claude Code's process as a session: what is written goes to its stdin, one JSON line at a time.
/// Dropping it closes stdin, which ends the session.
pub struct ClaudeProcessSession {
    pub input: mpsc::UnboundedSender<String>,
    pub pending: Arc<PendingControlRequests>,
    pub next_request_id: AtomicU64,
}

impl AgentSession for ClaudeProcessSession {
    fn send_prompt(&self, message: Value) -> Result<(), ClaudeError> {
        self.input.send(message.to_string()).map_err(|_| ClaudeError::Closed)
    }

    fn request(&self, request: Value) -> BoxFuture<'static, Result<Value, ClaudeError>> {
        let request_id = format!("req_{}", self.next_request_id.fetch_add(1, Ordering::Relaxed));
        let answer = self.pending.wait_for(&request_id);
        let line = json!({
            "type": CONTROL_REQUEST,
            "request_id": request_id,
            "request": request,
        });
        let sent = self.input.send(line.to_string());

        Box::pin(async move {
            sent.map_err(|_| ClaudeError::Closed)?;
            answer
                .await
                .map_err(|_| ClaudeError::Closed)?
                .map_err(ClaudeError::Refused)
        })
    }
}
