use super::constants::{FORBIDDEN_WAIT, SEND_LOOK, SEND_RETRY, SEND_RETRY_LIMIT};
use super::discord_api::DiscordApi;
use super::discord_link::DiscordLink;
use super::edit_progress::edit_progress;
use super::send_due_message::send_due_message;
use super::send_error::SendError;
use crate::work::flow::work_tools::WorkTools;

/// Writes to the owner for as long as the office runs: what is due in one message, and the progress of
/// their tasks into the messages already sent. A note is put away only once it is sent, so none is
/// lost while Discord is down.
pub async fn send_notes(tools: &WorkTools, api: &DiscordApi, link: &DiscordLink) {
    let mut retry = SEND_RETRY;
    loop {
        let sent = match link.connected_since() {
            Some(connected_since) => write_what_is_due(tools, api, connected_since).await,
            None => Ok(()),
        };
        let wait = match sent {
            Ok(()) => {
                retry = SEND_RETRY;
                SEND_LOOK
            }
            Err(SendError::NotBefore { wait, reason }) => {
                tracing::warn!(reason, ?wait, "writing to the owner has to wait");
                tokio::time::sleep(wait).await;
                continue;
            }
            Err(SendError::Forbidden(reason)) => {
                tracing::warn!(reason, "the bot may not write to the owner");
                tokio::time::sleep(FORBIDDEN_WAIT).await;
                continue;
            }
            Err(error) => {
                tracing::warn!(%error, ?retry, "the owner can't be written to yet");
                let wait = retry;
                retry = (retry * 2).min(SEND_RETRY_LIMIT);
                wait
            }
        };
        let is_woken = tokio::time::timeout(wait, tools.outgoing.notified()).await;
        drop(is_woken);
    }
}

async fn write_what_is_due(tools: &WorkTools, api: &DiscordApi, connected_since: i64) -> Result<(), SendError> {
    send_due_message(tools, api, connected_since).await?;

    edit_progress(tools, api).await
}
