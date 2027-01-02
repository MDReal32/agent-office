use super::thread_mirror::ThreadMirror;
use crate::work::discord::constants::HISTORY_PAGE;
use crate::work::discord::discord_message::DiscordMessage;
use crate::work::discord::send_error::SendError;
use crate::work::discord::server::webhook::Webhook;
use crate::work::talk::talk_message::TalkMessage;

/// The id of a word that reached its thread although no answer said so. The words go there one by one,
/// so whatever the webhook said after the last known one is it.
pub async fn find_lost_word(
    mirror: &ThreadMirror<'_>,
    webhook: &Webhook,
    message: &TalkMessage,
    thread_id: &str,
) -> Result<Option<String>, SendError> {
    let said = mirror.tools.talk.store.messages(message.feature_id)?;
    let last_known = said
        .iter()
        .filter(|earlier| earlier.id < message.id)
        .filter_map(|earlier| earlier.discord_id.as_deref()?.parse::<u64>().ok())
        .max()
        .map_or_else(|| thread_id.to_owned(), |id| id.to_string());
    let path = format!("/channels/{thread_id}/messages?after={last_known}&limit={HISTORY_PAGE}");
    let messages: Vec<DiscordMessage> = serde_json::from_value(mirror.client.get(&path).await?)
        .map_err(|error| SendError::Unreachable(error.to_string()))?;

    Ok(messages
        .into_iter()
        .find(|found| found.webhook_id.as_ref() == Some(&webhook.id))
        .map(|found| found.id))
}
