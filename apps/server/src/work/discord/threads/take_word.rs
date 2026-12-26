use super::constants::{OWNER_WORDS, THREAD_BOOK};
use super::thread_book::ThreadBook;
use crate::settings::discord_settings::DiscordSettings;
use crate::work::discord::discord_message::DiscordMessage;
use crate::work::discord::note_seen::note_seen;
use crate::work::store::work_store_service::WorkStoreService;

/// Keeps what the owner wrote in a feature's thread until the office has gone by it. What anybody else
/// writes there, the agents through their webhook included, is ignored. Answers whether it kept it.
pub fn take_word(
    store: &WorkStoreService,
    settings: &DiscordSettings,
    message: &DiscordMessage,
) -> rusqlite::Result<bool> {
    if message.guild_id.as_ref().is_some_and(|id| *id != settings.server_id) || !message.is_from_owner(settings) {
        return Ok(false);
    }
    let book: ThreadBook = store.value(THREAD_BOOK)?.unwrap_or_default();
    if book.feature_of(&message.channel_id).is_none() {
        return Ok(false);
    }
    let mut words: Vec<DiscordMessage> = store.value(OWNER_WORDS)?.unwrap_or_default();
    if !words.iter().any(|word| word.id == message.id) {
        words.push(message.clone());
        store.set_value(OWNER_WORDS, &words)?;
    }

    note_seen(store, message)
}
