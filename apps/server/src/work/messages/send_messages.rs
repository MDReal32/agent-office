use super::constants::{SEND_RETRY, SEND_RETRY_LIMIT};
use super::messenger::Messenger;
use super::send_error::SendError;
use crate::work::flow::work_tools::WorkTools;

/// Sends the owner what waits for them, the oldest first, for as long as the office runs. A message
/// leaves the list only once it is sent, so none is lost while the messenger is down.
pub async fn send_messages(tools: &WorkTools, messenger: &dyn Messenger) {
    let mut retry = SEND_RETRY;
    loop {
        let next = tools.store.next_outgoing().unwrap_or_else(|error| {
            tracing::error!(%error, "the messages for the owner can't be read");
            None
        });
        let Some(message) = next else {
            tools.outgoing.notified().await;
            continue;
        };
        let is_over = match messenger.send(&message).await {
            Ok(()) => true,
            Err(SendError::Refused(reason)) => {
                tracing::error!(reason, "a message for the owner was refused and is dropped");
                true
            }
            Err(SendError::NotBefore { wait, reason }) => {
                tracing::warn!(reason, ?wait, "a message for the owner has to wait");
                tokio::time::sleep(wait).await;
                false
            }
            Err(SendError::Unreachable(reason)) => {
                tracing::warn!(reason, ?retry, "a message for the owner can't be sent yet");
                let is_woken = tokio::time::timeout(retry, tools.outgoing.notified()).await;
                drop(is_woken);
                retry = (retry * 2).min(SEND_RETRY_LIMIT);
                false
            }
        };
        if !is_over {
            continue;
        }
        retry = SEND_RETRY;
        if let Err(error) = tools.store.remove_outgoing(message.id) {
            tracing::error!(%error, "a sent message can't be taken off the list");
            tokio::time::sleep(SEND_RETRY).await;
        }
    }
}
