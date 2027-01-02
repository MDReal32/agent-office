use super::constants::SEEN_MESSAGE;
use super::discord_message::DiscordMessage;
use crate::work::store::work_store_service::WorkStoreService;

/// Notes that everything in the channel up to this message was gone by, and answers whether the message
/// is new.
pub fn note_seen(store: &WorkStoreService, message: &DiscordMessage) -> rusqlite::Result<bool> {
    let key = format!("{SEEN_MESSAGE}{}", message.channel_id);
    let id: u64 = message.id.parse().unwrap_or_default();
    let seen: u64 = store.value(&key)?.unwrap_or_default();
    if id <= seen {
        return Ok(false);
    }
    store.set_value(&key, &id)?;

    Ok(true)
}
