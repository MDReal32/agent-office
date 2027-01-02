use std::sync::Arc;
use std::time::Duration;

use serde_json::Value;

use super::backup_model::BackupModel;
use super::claude_host::ClaudeHost;
use super::claude_session_options::ClaudeSessionOptions;
use super::claude_starter::ClaudeStarter;
use super::constants::TURN_SUCCEEDED;
use super::messages::claude_message::ClaudeMessage;
use super::user_message::user_message;

/// Asks Claude one thing in a one-off session whose tools `host` decides on, and answers its structured
/// output or why there is none. When its model's limit ends the turn, the session goes on with its
/// backup model. It ends with the answer, or once `timeout` is over. `on_cost` hears what the session
/// cost so far, in dollars.
pub async fn ask_claude_through(
    claude: &ClaudeStarter,
    options: ClaudeSessionOptions,
    host: Arc<dyn ClaudeHost>,
    prompt: &str,
    timeout: Duration,
    mut on_cost: impl FnMut(f64) + Send,
) -> Result<Value, String> {
    let options = ClaudeSessionOptions {
        is_one_off: true,
        ..options
    };
    let mut backup_model = BackupModel::new(options.backup_model.clone());
    let answer = async {
        let mut connection = claude.start(options, host).await.map_err(|error| error.to_string())?;
        connection
            .session
            .send_prompt(user_message(prompt, &[]))
            .map_err(|error| error.to_string())?;
        while let Some(received) = connection.messages.recv().await {
            let message = received.map_err(|error| error.to_string())?.message;
            if let ClaudeMessage::Result(result) = &message {
                on_cost(result.total_cost_usd);
            }
            if backup_model.takes(&message) {
                if matches!(message, ClaudeMessage::Result(_)) {
                    backup_model
                        .take_over(connection.session.as_ref())
                        .await
                        .map_err(|error| error.to_string())?;
                }
                continue;
            }
            let ClaudeMessage::Result(result) = message else {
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
