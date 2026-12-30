use super::answer_clean_request::answer_clean_request;
use super::clean_ending::CleanEnding;
use super::clean_server::clean_server;
use super::constants::PREPARE_RETRY;
use super::read_clean_request::read_clean_request;
use super::wait_to_retry::wait_to_retry;
use crate::work::discord::discord_client::DiscordClient;
use crate::work::discord::send_error::SendError;
use crate::work::flow::work_tools::WorkTools;

/// Cleans the server when the owner asked for it, also before a restart, and tells them what changed
/// where they asked. A wish for another server than this one is never carried out: the owner hears
/// that, and may ask again. While Discord can't be reached or slows the bot down, it tries again by
/// itself, so the owner hears once. The clean goes on from what the wish holds of earlier tries, also
/// those before a restart, so all of it is told in the end. What else goes wrong is told with what
/// changed until then, and the owner may ask again.
pub async fn clean_on_request(tools: &WorkTools, client: &DiscordClient, server_id: &str) {
    let mut request = match read_clean_request(&tools.store) {
        Ok(Some(request)) => request,
        Ok(None) => return,
        Err(error) => {
            tracing::error!(%error, "the owner's wish for a clean of the Discord server can't be read");
            return;
        }
    };
    if request.server_id != server_id {
        answer_clean_request(tools, request, CleanEnding::OtherServer);
        return;
    }
    let mut retry = PREPARE_RETRY;
    let cleaned = loop {
        let error = match clean_server(tools, client, server_id, &mut request.changed).await {
            Err(error @ (SendError::NotBefore { .. } | SendError::Unreachable(_))) => error,
            cleaned => break cleaned,
        };
        let wait = wait_to_retry(&error, &mut retry);
        tracing::warn!(%error, ?wait, "the Discord server can't be cleaned yet");
        tokio::time::sleep(wait).await;
    };
    let ending = cleaned.as_ref().err().map_or(CleanEnding::Done, CleanEnding::Broken);

    answer_clean_request(tools, request, ending);
}
