use serde_json::{Value, json};

use super::constants::BACKUP_MODEL_PROMPT;
use crate::claude::agent_session::AgentSession;
use crate::claude::claude_error::ClaudeError;
use crate::claude::messages::claude_message::ClaudeMessage;
use crate::claude::user_message::user_message;

/// Moves a session to its backup model, once, when a turn ends because its model's limit is reached or
/// the plan doesn't cover it. Claude Code changes models by itself only when one is overloaded or gone.
#[derive(Debug)]
pub struct BackupModel {
    model: Option<String>,
    is_limited: bool,
}

impl BackupModel {
    pub fn new(model: Option<String>) -> Self {
        Self {
            model,
            is_limited: false,
        }
    }

    /// Whether the message only says that the model's limit is reached, which the backup model makes up
    /// for, so nobody needs to read it.
    pub fn takes(&mut self, message: &ClaudeMessage) -> bool {
        if self.model.is_none() {
            return false;
        }
        if let ClaudeMessage::Assistant(assistant) = message
            && assistant.parent_tool_use_id.is_none()
        {
            self.is_limited = assistant.is_rate_limited();
        }

        self.is_limited && matches!(message, ClaudeMessage::Assistant(_) | ClaudeMessage::Result(_))
    }

    /// Carries the turn that reached the limit on with the backup model.
    pub async fn take_over(&mut self, session: &dyn AgentSession) -> Result<(), ClaudeError> {
        self.is_limited = false;
        let Some(model) = self.model.take() else {
            return Ok(());
        };
        tracing::info!(
            model,
            "the model's limit is reached, so the session goes on with its backup model"
        );
        session.request(set_model(&model)).await?;

        session.send_prompt(user_message(BACKUP_MODEL_PROMPT, &[]))
    }
}

fn set_model(model: &str) -> Value {
    json!({ "subtype": "set_model", "model": model })
}
