use super::server_answer::ServerAnswer;
use crate::work::store::work_store_service::WorkStoreService;

/// What the owner last answered about this server, if they did.
pub fn read_server_answer(store: &WorkStoreService, server_id: &str) -> rusqlite::Result<Option<ServerAnswer>> {
    store.value(&ServerAnswer::key(server_id))
}
