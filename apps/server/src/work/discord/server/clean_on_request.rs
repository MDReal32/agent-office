use super::clean_request::CleanRequest;
use super::clean_server::clean_server;
use super::constants::{CLEAN_REQUEST, PREPARE_RETRY};
use super::describe_clean::describe_clean;
use super::read_clean_request::read_clean_request;
use super::wait_to_retry::wait_to_retry;
use crate::work::discord::discord_client::DiscordClient;
use crate::work::discord::send_error::SendError;
use crate::work::flow::work_tools::WorkTools;
use crate::work::owner::owner_note::OwnerNote;

/// Cleans the server when the owner asked for it, also before a restart, and tells them what changed
/// where they asked. While Discord can't be reached or slows the bot down, it tries again by itself,
/// so the owner hears once. What else goes wrong is told, and the owner may ask again. The wish is put
/// away only once the owner was told.
pub async fn clean_on_request(tools: &WorkTools, client: &DiscordClient, server_id: &str) {
    let request = match read_clean_request(&tools.store) {
        Ok(Some(request)) => request,
        Ok(None) => return,
        Err(error) => {
            tracing::error!(%error, "the owner's wish for a clean of the Discord server can't be read");
            return;
        }
    };
    let mut retry = PREPARE_RETRY;
    let cleaned = loop {
        let error = match clean_server(tools, client, server_id).await {
            Err(error @ (SendError::NotBefore { .. } | SendError::Unreachable(_))) => error,
            cleaned => break cleaned,
        };
        let wait = wait_to_retry(&error, &mut retry);
        tracing::warn!(%error, ?wait, "the Discord server can't be cleaned yet");
        tokio::time::sleep(wait).await;
    };
    let text = match cleaned {
        Ok(report) => describe_clean(&report),
        Err(error) => {
            format!("I couldn't clean the Discord server: {error}. Write “clean the server” to try again.")
        }
    };
    tools.tell_owner(OwnerNote {
        place: request.place,
        ..OwnerNote::reply(text)
    });
    if let Err(error) = tools.store.set_value(CLEAN_REQUEST, &None::<CleanRequest>) {
        tracing::error!(%error, "a finished clean of the Discord server can't be put away");
    }
}
