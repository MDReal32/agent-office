use std::sync::Arc;
use std::time::Duration;

use serde_json::Value;

use super::claude_session_options::ClaudeSessionOptions;
use super::claude_starter::ClaudeStarter;
use super::constants::TURN_SUCCEEDED;
use super::messages::claude_message::ClaudeMessage;
use super::one_off_host::OneOffHost;
use super::user_message::user_message;

/// Asks Claude one thing in a one-off session, and answers its structured output or why there is
/// none. The session ends with the answer, or once `timeout` is over.
pub async fn ask_claude(
    claude: &ClaudeStarter,
    options: ClaudeSessionOptions,
    prompt: &str,
    timeout: Duration,
) -> Result<Value, String> {
    let options = ClaudeSessionOptions {
        is_one_off: true,
        ..options
    };
    let answer = async {
        let mut connection = claude
            .start(options, Arc::new(OneOffHost))
            .await
            .map_err(|error| error.to_string())?;
        connection
            .session
            .send_prompt(user_message(prompt, &[]))
            .map_err(|error| error.to_string())?;
        while let Some(received) = connection.messages.recv().await {
            let ClaudeMessage::Result(result) = received.map_err(|error| error.to_string())?.message else {
                continue;
            };
            if result.subtype != TURN_SUCCEEDED {
                return Err(result.subtype);
            }
            if result.is_error {
                return Err(result.result.unwrap_or_else(|| "the turn failed".to_owned()));
            }

            return result
                .structured_output
                .ok_or_else(|| "the answer was not in the form asked for".to_owned());
        }

        Err("the session ended without an answer".to_owned())
    };

    tokio::time::timeout(timeout, answer)
        .await
        .unwrap_or_else(|_| Err(format!("no answer came within {} seconds", timeout.as_secs())))
}
