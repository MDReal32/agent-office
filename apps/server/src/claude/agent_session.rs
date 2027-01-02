use futures_util::future::BoxFuture;
use serde_json::Value;

use super::claude_error::ClaudeError;

/// The running session the office writes to: Claude Code's process, or a stand-in in the tests.
pub trait AgentSession: Send + Sync {
    fn send_prompt(&self, message: Value) -> Result<(), ClaudeError>;

    /// A control request, such as reading the plan's usage, answered with its response.
    fn request(&self, request: Value) -> BoxFuture<'static, Result<Value, ClaudeError>>;
}
