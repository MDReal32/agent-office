use super::constants::{PREPARE_RETRY, PREPARE_RETRY_LIMIT};
use super::prepare_server::prepare_server;
use super::server_places::ServerPlaces;
use crate::work::discord::discord_client::DiscordClient;
use crate::work::discord::send_error::SendError;
use crate::work::flow::work_tools::WorkTools;

/// Prepares the server once, and tries until it worked.
pub async fn keep_server(tools: &WorkTools, client: &DiscordClient, server_id: &str) -> ServerPlaces {
    let mut retry = PREPARE_RETRY;
    loop {
        let wait = match prepare_server(tools, client, server_id).await {
            Ok(places) => {
                tracing::info!(roles = places.roles.len(), "the Discord server is ready");
                return places;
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
