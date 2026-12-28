use super::discord_api::DiscordApi;
use super::find_channel::find_channel;
use super::owner_channel::OwnerChannel;
use super::pictures::read_pictures::read_pictures;
use super::send_error::SendError;
use super::server::forget_channel::forget_channel;
use super::tasks::keep_card::keep_card;
use super::tasks::read_cards::read_cards;
use super::tasks::task_card::TaskCard;
use crate::work::flow::work_tools::WorkTools;
use crate::work::owner::owner_message::OwnerMessage;
use crate::work::owner::prepare_message::prepare_message;
use crate::work::owner::settle_message::settle_message;

/// Sends the owner one of the messages that are due, and answers whether there was one.
pub async fn send_due_message(tools: &WorkTools, api: &DiscordApi, connected_since: i64) -> Result<bool, SendError> {
    let Some(message) = prepare_message(tools, connected_since)? else {
        return Ok(false);
    };
    let channel = find_channel(tools, api, &message.place).await?;
    let pictures = read_pictures(&tools.chat.images, &message.image_ids());
    match api.send(&channel, &message, &pictures).await {
        Ok(message_id) => make_card(tools, api, &channel, &message, message_id)?,
        Err(SendError::Refused(reason)) => {
            tracing::error!(reason, "a message for the owner was refused and is dropped");
        }
        Err(SendError::Gone) if !channel.is_direct => {
            forget_channel(&tools.store, &api.settings.server_id, &channel.id)?;
            return Ok(true);
        }
        Err(error) => return Err(error),
    }
    settle_message(tools, &message)?;

    Ok(true)
}

/// An answer about one task alone in its project's channel becomes the message that shows how far the
/// task is, unless it has one.
fn make_card(
    tools: &WorkTools,
    api: &DiscordApi,
    channel: &OwnerChannel,
    message: &OwnerMessage,
    message_id: String,
) -> rusqlite::Result<()> {
    let Some(project) = message.place.project().filter(|_| !channel.is_direct) else {
        return Ok(());
    };
    let feature_ids = message.feature_ids();
    let [feature_id] = feature_ids.as_slice() else {
        return Ok(());
    };
    let (store, server_id) = (&tools.store, &api.settings.server_id);
    if read_cards(store, server_id)?.cards.contains_key(feature_id) {
        return Ok(());
    }
    let feature = store.feature(*feature_id)?;
    if feature.is_none_or(|feature| feature.project != project) {
        return Ok(());
    }
    let card = TaskCard {
        channel_id: channel.id.clone(),
        message_id,
        answer: Some(message.text.clone()),
        shown: message.text.clone(),
        edited_at: tools.clock.now(),
    };
    keep_card(store, server_id, *feature_id, Some(card))?;
    tools.talk.spoken.notify_one();

    Ok(())
}
