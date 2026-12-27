use std::path::Path;
use std::sync::Arc;

use serde_json::Value;

use super::constants::{PROBE_MODEL, PROBE_PROMPT};
use crate::claude::claude_error::ClaudeError;
use crate::claude::claude_session_options::ClaudeSessionOptions;
use crate::claude::claude_starter::ClaudeStarter;
use crate::claude::messages::claude_message::ClaudeMessage;
use crate::claude::one_off_host::OneOffHost;
use crate::claude::user_message::user_message;
use crate::settings::environment::Environment;

/// Has Claude say one word and answers what came with it about the plan's usage: each answer comes with
/// both windows, even one that has only just started.
pub async fn ask_for_one_word(
    claude: &ClaudeStarter,
    folder: &Path,
    environment: &Environment,
) -> Result<Option<Value>, ClaudeError> {
    let options = ClaudeSessionOptions {
        cwd: folder.to_path_buf(),
        environment: environment.clone(),
        model: Some(PROBE_MODEL.to_owned()),
        tools: Some(Vec::new()),
        system_prompt: Some(PROBE_PROMPT.to_owned()),
        max_turns: Some(1),
        is_one_off: true,
        ..ClaudeSessionOptions::default()
    };
    let mut connection = claude.start(options, Arc::new(OneOffHost)).await?;
    connection.session.send_prompt(user_message(PROBE_PROMPT, &[]))?;
    let mut usage = None;
    while let Some(received) = connection.messages.recv().await {
        match received?.message {
            ClaudeMessage::RateLimitEvent(event) => usage = Some(event.rate_limit_info),
            ClaudeMessage::Result(_) => break,
            _ => {}
        }
    }

    Ok(usage)
}
