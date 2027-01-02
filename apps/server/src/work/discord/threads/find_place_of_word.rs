use super::constants::THREAD_BOOK;
use super::thread_book::ThreadBook;
use crate::work::discord::server::server_places::ServerPlaces;
use crate::work::flow::work_tools::WorkTools;
use crate::work::owner::owner_place::OwnerPlace;

/// Where the owner gets an answer to what they wrote in a channel, a task's thread or an idea's post:
/// in the channel itself, and otherwise in the project's.
pub fn find_place_of_word(tools: &WorkTools, places: &ServerPlaces, channel_id: &str) -> rusqlite::Result<OwnerPlace> {
    if let Some(place) = places.place_of(channel_id) {
        return Ok(place);
    }
    if let Some(idea) = tools.ideas.store.idea_of_post(channel_id)? {
        return Ok(OwnerPlace::Project(idea.project));
    }
    let book: ThreadBook = tools.store.value(THREAD_BOOK)?.unwrap_or_default();
    let feature = match book.feature_of(channel_id) {
        Some(id) => tools.store.feature(id)?,
        None => None,
    };

    Ok(feature.map_or(OwnerPlace::General, |feature| OwnerPlace::Project(feature.project)))
}
