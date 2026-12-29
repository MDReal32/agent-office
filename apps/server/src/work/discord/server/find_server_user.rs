use super::constants::{PREPARE_RETRY, PREPARE_RETRY_LIMIT};
use super::read_server_user::read_server_user;
use super::server_user::ServerUser;
use crate::work::discord::discord_client::DiscordClient;
use crate::work::discord::send_error::SendError;
use crate::work::flow::work_tools::WorkTools;

/// Reads which office uses the server, and tries until Discord lets it.
pub async fn find_server_user(tools: &WorkTools, client: &DiscordClient, server_id: &str) -> ServerUser {
    let mut retry = PREPARE_RETRY;
    loop {
        let wait = match read_server_user(tools, client, server_id).await {
            Ok(user) => return user,
            Err(SendError::NotBefore { wait, reason }) => {
                tracing::warn!(reason, ?wait, "reading the Discord server has to wait");
                wait
            }
            Err(error) => {
                tracing::warn!(%error, ?retry, "the Discord server can't be read yet");
                let wait = retry;
                retry = (retry * 2).min(PREPARE_RETRY_LIMIT);
                wait
            }
        };
        tokio::time::sleep(wait).await;
    }
}
