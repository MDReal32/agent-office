use tokio::time::sleep;

use super::constants::{TYPING_DELAY, TYPING_EVERY};
use super::discord_api::DiscordApi;
use super::discord_link::DiscordLink;
use crate::work::flow::work_tools::WorkTools;

/// Shows the owner that the coordinator is writing, for as long as an answer to them takes. One that is
/// there at once shows nothing. It is only a sign, so one that fails is let go.
pub async fn show_typing(tools: &WorkTools, api: &DiscordApi, link: &DiscordLink) {
    let mut answering = tools.presence.subscribe();
    loop {
        if answering.wait_for(|count| *count > 0).await.is_err() {
            return;
        }
        sleep(TYPING_DELAY).await;
        while tools.presence.is_being_answered() {
            if link.connected_since().is_some()
                && let Err(error) = api.type_to_owner().await
            {
                tracing::debug!(%error, "the owner can't be shown that an answer is coming");
            }
            sleep(TYPING_EVERY).await;
        }
    }
}
