use super::clean_request::CleanRequest;
use super::constants::CLEAN_REQUEST;
use crate::work::store::work_store_service::WorkStoreService;

/// The clean the owner asked for and the bot didn't do yet, if there is one.
pub fn read_clean_request(store: &WorkStoreService) -> rusqlite::Result<Option<CleanRequest>> {
    Ok(store.value::<Option<CleanRequest>>(CLEAN_REQUEST)?.flatten())
}
