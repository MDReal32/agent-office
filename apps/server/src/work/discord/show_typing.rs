use tokio::time::sleep;

use super::constants::{TYPING_DELAY, TYPING_EVERY};
use super::discord_api::DiscordApi;
use super::discord_link::DiscordLink;
use super::find_channel::find_channel;
use super::send_error::SendError;
use super::waiting_places::waiting_places;
use crate::work::owner::is_answer_coming::is_answer_coming;
use crate::work::service::work_service::WorkService;

/// Shows the owner that the coordinator is writing, from their message to its answer. One that is there
/// at once shows nothing. It is only a sign, so one that fails is let go.
pub async fn show_typing(work: &WorkService, api: &DiscordApi, link: &DiscordLink) {
    let mut answering = work.tools.presence.subscribe();
    let mut inbox = work.inbox.subscribe();
    loop {
        let is_running = tokio::select! {
            change = answering.changed() => change.is_ok(),
            change = inbox.changed() => change.is_ok(),
        };
        if !is_running {
            return;
        }
        sleep(TYPING_DELAY).await;
        while is_answer_coming(&work.tools).unwrap_or_else(|error| {
            tracing::error!(%error, "the owner's waiting messages can't be read");
            false
        }) {
            if link.connected_since().is_some()
                && let Err(error) = type_to_owner(work, api).await
            {
                tracing::debug!(%error, "the owner can't be shown that an answer is coming");
            }
            sleep(TYPING_EVERY).await;
        }
    }
}

async fn type_to_owner(work: &WorkService, api: &DiscordApi) -> Result<(), SendError> {
    for place in waiting_places(&work.tools)? {
        let channel = find_channel(&work.tools, api, &place).await?;
        api.show_typing(&channel.id).await?;
    }

    Ok(())
}
