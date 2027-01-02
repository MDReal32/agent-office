use std::collections::HashMap;
use std::sync::Mutex;

use serde_json::Value;
use tokio::sync::oneshot;

/// The office's control requests Claude Code has not answered yet, by request id.
#[derive(Debug, Default)]
pub struct PendingControlRequests {
    waiting: Mutex<HashMap<String, oneshot::Sender<Result<Value, String>>>>,
}

impl PendingControlRequests {
    pub fn wait_for(&self, request_id: &str) -> oneshot::Receiver<Result<Value, String>> {
        let (sender, receiver) = oneshot::channel();
        self.lock().insert(request_id.to_owned(), sender);

        receiver
    }

    pub fn resolve(&self, request_id: &str, outcome: Result<Value, String>) {
        let Some(sender) = self.lock().remove(request_id) else {
            tracing::warn!(
                request_id,
                "Claude Code answered a control request the office did not send"
            );
            return;
        };
        if sender.send(outcome).is_err() {
            tracing::debug!(request_id, "nobody waits for the control request's answer any more");
        }
    }

    /// Drops every waiting request, so each waiter learns the session is closed.
    pub fn abandon_all(&self) {
        self.lock().clear();
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, HashMap<String, oneshot::Sender<Result<Value, String>>>> {
        self.waiting.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}
