use super::constants::PREPARE_RETRY;
use super::prepare_server::prepare_server;
use super::wait_to_retry::wait_to_retry;
use crate::work::discord::discord_client::DiscordClient;
use crate::work::discord::discord_link::DiscordLink;
use crate::work::flow::work_tools::WorkTools;

/// Prepares the server once, and tries until it worked. Messages to the owner wait for the first try only.
pub async fn keep_server(tools: &WorkTools, client: &DiscordClient, server_id: &str, link: &DiscordLink) {
    let mut retry = PREPARE_RETRY;
    loop {
        let prepared = prepare_server(tools, client, server_id).await;
        link.note_channels();
        tools.outgoing.notify_one();
        let error = match prepared {
            Ok(places) => {
                tracing::info!(roles = places.roles.len(), "the Discord server is ready");
                return;
            }
            Err(error) => error,
        };
        let wait = wait_to_retry(&error, &mut retry);
        tracing::warn!(%error, ?wait, "the Discord server isn't ready yet");
        tokio::time::sleep(wait).await;
    }
}
