use futures_util::FutureExt;

use super::discord_api::DiscordApi;
use super::discord_link::DiscordLink;
use super::repeat_sending::repeat_sending;
use super::send_due_message::send_due_message;
use super::send_error::SendError;
use super::tasks::edit_cards::edit_cards;
use super::tasks::post_cards::post_cards;
use crate::work::flow::work_tools::WorkTools;

/// Writes to the owner for as long as the office runs: what is due, in one message for each place, and
/// how far their tasks are into the tasks' own messages. A note is put away only once it is sent, so none is
/// lost while Discord is down.
pub async fn send_notes(tools: &WorkTools, api: &DiscordApi, link: &DiscordLink) {
    repeat_sending("messages to the owner", &tools.outgoing, || {
        write_what_is_due(tools, api, link).boxed()
    })
    .await;
}

async fn write_what_is_due(tools: &WorkTools, api: &DiscordApi, link: &DiscordLink) -> Result<(), SendError> {
    let Some(connected_since) = link.connected_since() else {
        return Ok(());
    };
    if !link.knows_channels() {
        return Ok(());
    }
    while send_due_message(tools, api, connected_since).await? {}
    post_cards(tools, api).await?;

    edit_cards(tools, api).await
}
