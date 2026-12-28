use super::constants::SERVER_PLACES;
use super::server_places::ServerPlaces;
use crate::work::store::work_store_service::WorkStoreService;

/// What the office made in this server, so far. Another server starts with nothing.
pub fn read_places(store: &WorkStoreService, server_id: &str) -> rusqlite::Result<ServerPlaces> {
    let known: Option<ServerPlaces> = store.value(SERVER_PLACES)?;

    Ok(known
        .filter(|places| places.server_id == server_id)
        .unwrap_or_else(|| ServerPlaces {
            server_id: server_id.to_owned(),
            ..ServerPlaces::default()
        }))
}
