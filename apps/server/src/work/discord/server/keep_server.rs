use super::constants::{PREPARE_RETRY, PREPARE_RETRY_LIMIT};
use super::prepare_server::prepare_server;
use crate::work::discord::discord_client::DiscordClient;
use crate::work::discord::discord_link::DiscordLink;
use crate::work::discord::send_error::SendError;
use crate::work::flow::work_tools::WorkTools;

/// Prepares the server once, and tries until it worked. Messages to the owner wait for the first try only.
pub async fn keep_server(tools: &WorkTools, client: &DiscordClient, server_id: &str, link: &DiscordLink) {
    let mut retry = PREPARE_RETRY;
    loop {
        let prepared = prepare_server(tools, client, server_id).await;
        link.note_channels();
        tools.outgoing.notify_one();
        let wait = match prepared {
            Ok(places) => {
                tracing::info!(roles = places.roles.len(), "the Discord server is ready");
                return;
            }
            Err(SendError::NotBefore { wait, reason }) => {
                tracing::warn!(reason, ?wait, "preparing the Discord server has to wait");
                wait
            }
            Err(error) => {
                tracing::warn!(%error, ?retry, "the Discord server isn't ready yet");
                let wait = retry;
                retry = (retry * 2).min(PREPARE_RETRY_LIMIT);
                wait
            }
        };
        tokio::time::sleep(wait).await;
    }
}
