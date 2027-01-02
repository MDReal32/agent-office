use std::sync::Arc;

use serde_json::Value;
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::{Child, ChildStdout};
use tokio::sync::mpsc;

use super::answer_control_request::answer_control_request;
use super::claude_error::ClaudeError;
use super::claude_host::ClaudeHost;
use super::constants::{CONTROL_CANCEL_REQUEST, CONTROL_REQUEST, CONTROL_RESPONSE, SESSION_CLOSE_GRACE};
use super::messages::claude_message::ClaudeMessage;
use super::pending_control_requests::PendingControlRequests;
use super::received_message::ReceivedMessage;

/// Everything Claude Code writes, until it stops: answers to the office's requests go to their
/// waiters, its own requests to the host, and every other message to `messages`, closed by an error
/// when the process failed. Once nobody reads `messages` any more, the session has been let go, and a
/// process that doesn't end by itself is stopped.
pub async fn read_claude_output(
    stdout: ChildStdout,
    mut child: Child,
    host: Arc<dyn ClaudeHost>,
    input: mpsc::WeakUnboundedSender<String>,
    pending: Arc<PendingControlRequests>,
    messages: mpsc::UnboundedSender<Result<ReceivedMessage, ClaudeError>>,
) {
    let forward = |item: Result<ReceivedMessage, ClaudeError>| {
        if messages.send(item).is_err() {
            tracing::debug!("nobody reads the session's output any more");
        }
    };
    let mut lines = BufReader::new(stdout).lines();
    let overstayed = async {
        messages.closed().await;
        tokio::time::sleep(SESSION_CLOSE_GRACE).await;
    };
    tokio::pin!(overstayed);
    loop {
        let read = tokio::select! {
            read = lines.next_line() => read,
            () = &mut overstayed => {
                if let Err(error) = child.start_kill() {
                    tracing::warn!(%error, "Claude Code could not be stopped");
                }
                break;
            }
        };
        let line = match read {
            Ok(Some(line)) => line,
            Ok(None) => break,
            Err(error) => {
                forward(Err(ClaudeError::Read(error)));
                break;
            }
        };
        let Ok(value) = serde_json::from_str::<Value>(&line) else {
            tracing::warn!(line, "Claude Code wrote a line that is no JSON");
            continue;
        };
        match value["type"].as_str() {
            Some(CONTROL_RESPONSE) => {
                let response = &value["response"];
                let request_id = response["request_id"].as_str().unwrap_or_default();
                let outcome = match response["subtype"].as_str() {
                    Some("success") => Ok(response["response"].clone()),
                    _ => Err(response["error"].as_str().unwrap_or("no reason given").to_owned()),
                };
                pending.resolve(request_id, outcome);
            }
            Some(CONTROL_REQUEST) => {
                let request_id = value["request_id"].as_str().unwrap_or_default().to_owned();
                tokio::spawn(answer_control_request(
                    request_id,
                    value["request"].clone(),
                    host.clone(),
                    input.clone(),
                ));
            }
            Some(CONTROL_CANCEL_REQUEST) => {
                tracing::debug!(
                    request_id = value["request_id"].as_str(),
                    "Claude Code withdrew a request"
                );
            }
            _ => {
                let session_id = value["session_id"].as_str().map(str::to_owned);
                match serde_json::from_value::<ClaudeMessage>(value) {
                    Ok(message) => {
                        forward(Ok(ReceivedMessage { session_id, message }));
                    }
                    Err(error) => tracing::warn!(%error, "a message from Claude Code could not be read"),
                }
            }
        }
    }
    pending.abandon_all();
    match child.wait().await {
        Ok(status) if !status.success() => {
            forward(Err(ClaudeError::Exited(status)));
        }
        Ok(_) => {}
        Err(error) => {
            forward(Err(ClaudeError::Read(error)));
        }
    }
}
