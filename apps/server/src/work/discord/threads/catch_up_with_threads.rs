use serde::Deserialize;

use super::constants::THREAD_BOOK;
use super::take_word::take_word;
use super::thread_book::ThreadBook;
use crate::work::discord::constants::{HISTORY_PAGE, SEEN_MESSAGE};
use crate::work::discord::discord_api::DiscordApi;
use crate::work::discord::send_error::SendError;
use crate::work::store::work_store_service::WorkStoreService;

#[derive(Debug, Deserialize)]
struct ActiveThreads {
    threads: Vec<ActiveThread>,
}

#[derive(Debug, Deserialize)]
struct ActiveThread {
    id: String,
    #[serde(default)]
    last_message_id: Option<String>,
}

/// Takes what the owner wrote in the threads while the office wasn't connected. Discord names the
/// newest message of each thread, so only those with something new are read.
pub async fn catch_up_with_threads(store: &WorkStoreService, api: &DiscordApi) -> Result<(), SendError> {
    let book: ThreadBook = store.value(THREAD_BOOK)?.unwrap_or_default();
    if book.threads.is_empty() {
        return Ok(());
    }
    let path = format!("/guilds/{}/threads/active", api.settings.server_id);
    let active: ActiveThreads = serde_json::from_value(api.client.get(&path).await?)
        .map_err(|error| SendError::Unreachable(error.to_string()))?;
    for thread in active.threads {
        if book.feature_of(&thread.id).is_some() {
            read_thread(store, api, &thread).await?;
        }
    }

    Ok(())
}

async fn read_thread(store: &WorkStoreService, api: &DiscordApi, thread: &ActiveThread) -> Result<(), SendError> {
    let key = format!("{SEEN_MESSAGE}{}", thread.id);
    let started: u64 = thread.id.parse().unwrap_or_default();
    let mut seen = store.value::<u64>(&key)?.unwrap_or(started);
    let last: Option<u64> = thread.last_message_id.as_ref().and_then(|id| id.parse().ok());
    if last.is_some_and(|last| last <= seen) {
        return Ok(());
    }
    loop {
        let messages = api.messages_after(&thread.id, seen).await?;
        for message in &messages {
            take_word(store, &api.settings, message)?;
            seen = seen.max(message.id.parse().unwrap_or_default());
        }
        store.set_value(&key, &seen)?;
        if messages.len() < HISTORY_PAGE {
            return Ok(());
        }
    }
}
