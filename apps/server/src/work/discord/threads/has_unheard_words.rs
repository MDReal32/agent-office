use super::constants::OWNER_WORDS;
use crate::work::discord::discord_message::DiscordMessage;
use crate::work::store::work_store_service::WorkStoreService;

/// Whether the owner wrote something in the server that the office hasn't gone by yet.
pub fn has_unheard_words(store: &WorkStoreService) -> rusqlite::Result<bool> {
    let words: Option<Vec<DiscordMessage>> = store.value(OWNER_WORDS)?;

    Ok(words.is_some_and(|words| !words.is_empty()))
}
