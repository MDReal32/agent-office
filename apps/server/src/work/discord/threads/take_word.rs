use super::constants::{OWNER_WORDS, THREAD_BOOK};
use super::thread_book::ThreadBook;
use crate::settings::discord_settings::DiscordSettings;
use crate::work::discord::discord_message::DiscordMessage;
use crate::work::discord::note_seen::note_seen;
use crate::work::discord::server::read_places::read_places;
use crate::work::flow::work_tools::WorkTools;

/// Keeps what the owner wrote in one of the office's channels, in a task's thread or under an idea until
/// the office has gone by it. What anybody else writes there, the agents through their webhook included,
/// is ignored. Answers whether it kept it.
pub fn take_word(tools: &WorkTools, settings: &DiscordSettings, message: &DiscordMessage) -> rusqlite::Result<bool> {
    if message.guild_id.as_ref().is_some_and(|id| *id != settings.server_id) || !message.is_from_owner(settings) {
        return Ok(false);
    }
    let store = &tools.store;
    let book: ThreadBook = store.value(THREAD_BOOK)?.unwrap_or_default();
    let is_thread = book.feature_of(&message.channel_id).is_some();
    let is_talk = read_places(store, &settings.server_id)?
        .place_of(&message.channel_id)
        .is_some();
    if !is_talk && !is_thread && tools.ideas.store.idea_of_post(&message.channel_id)?.is_none() {
        return Ok(false);
    }
    let mut words: Vec<DiscordMessage> = store.value(OWNER_WORDS)?.unwrap_or_default();
    if !words.iter().any(|word| word.id == message.id) {
        words.push(message.clone());
        store.set_value(OWNER_WORDS, &words)?;
    }

    note_seen(store, message)
}
