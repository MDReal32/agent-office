use std::sync::Arc;
use std::time::Duration;

use serde_json::Value;

use super::ask_claude_through::ask_claude_through;
use super::claude_session_options::ClaudeSessionOptions;
use super::claude_starter::ClaudeStarter;
use super::one_off_host::OneOffHost;

/// Asks Claude one thing in a one-off session, and answers its structured output or why there is none.
pub async fn ask_claude(
    claude: &ClaudeStarter,
    options: ClaudeSessionOptions,
    prompt: &str,
    timeout: Duration,
) -> Result<Value, String> {
    ask_claude_through(claude, options, Arc::new(OneOffHost), prompt, timeout, |_| {}).await
}
