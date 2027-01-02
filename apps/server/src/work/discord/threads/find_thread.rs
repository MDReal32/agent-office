use serde_json::json;

use super::constants::{THREAD_BOOK, THREAD_NAME_LIMIT, THREAD_REST};
use super::thread_book::ThreadBook;
use super::thread_mirror::ThreadMirror;
use super::thread_of::ThreadOf;
use crate::work::discord::read_text::read_text;
use crate::work::discord::send_error::SendError;
use crate::work::discord::server::server_places::ServerPlaces;
use crate::work::discord::tasks::name_task::name_task;
use crate::work::discord::tasks::read_cards::read_cards;
use crate::work::discord::tasks::task_card::TaskCard;
use crate::work::tasks::feature::Feature;
use crate::work::tasks::feature_state::FeatureState;

/// The feature's thread, which starts under the message that shows how far it is.
pub async fn find_thread(
    mirror: &ThreadMirror<'_>,
    places: &ServerPlaces,
    book: &mut ThreadBook,
    feature: &Feature,
) -> Result<ThreadOf, SendError> {
    if let Some(known) = book.threads.get(&feature.id) {
        return Ok(known.clone().map_or(ThreadOf::Never, ThreadOf::Open));
    }
    let store = &mirror.tools.store;
    let card = match read_cards(store, &places.server_id)?.cards.get(&feature.id) {
        Some(Some(card)) => card.clone(),
        Some(None) => return Ok(ThreadOf::Never),
        None => {
            let is_over = matches!(feature.state, FeatureState::Shipped | FeatureState::Cancelled);
            if is_over || places.channel_of_project(&feature.project).is_none() {
                return Ok(ThreadOf::Never);
            }
            return Ok(ThreadOf::Later);
        }
    };
    let thread = start_thread(mirror, &card, &name_task(feature, THREAD_NAME_LIMIT)).await?;
    book.threads.insert(feature.id, thread.clone());
    store.set_value(THREAD_BOOK, book)?;

    Ok(thread.map_or(ThreadOf::Never, ThreadOf::Open))
}

/// Starts the thread, or answers None when the message is gone. Discord gives a thread the id of its
/// message and starts only one there, so one that was started without an answer is found by that.
async fn start_thread(mirror: &ThreadMirror<'_>, card: &TaskCard, name: &str) -> Result<Option<String>, SendError> {
    let body = json!({ "name": name, "auto_archive_duration": THREAD_REST });
    let path = format!("/channels/{}/messages/{}/threads", card.channel_id, card.message_id);
    match mirror.client.post(&path, &body).await {
        Ok(thread) => read_text(&thread, "id").map(Some),
        Err(SendError::AlreadyThere) => Ok(Some(card.message_id.clone())),
        Err(SendError::Gone) => Ok(None),
        Err(error) => Err(error),
    }
}
