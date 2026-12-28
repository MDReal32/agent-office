use super::constants::SERVER_PLACES;
use super::read_places::read_places;
use crate::work::store::work_store_service::WorkStoreService;

/// Lets go of a channel the owner deleted, so what belongs there goes to the next best place. The next
/// start makes it anew.
pub fn forget_channel(store: &WorkStoreService, server_id: &str, channel_id: &str) -> rusqlite::Result<()> {
    tracing::warn!("a channel of the office was deleted in the Discord server");
    let mut places = read_places(store, server_id)?;
    places.forget(channel_id);

    store.set_value(SERVER_PLACES, &places)
}
