use super::clean_request::CleanRequest;
use super::constants::CLEAN_REQUEST;
use crate::work::store::work_store_service::WorkStoreService;

/// Keeps the owner's wish for a clean of a server. A wish kept already for that server stays as it is,
/// so the server is cleaned once, and one left over for another server gives way to this one.
pub fn keep_clean_request(store: &WorkStoreService, request: CleanRequest) -> rusqlite::Result<()> {
    store.change_value(CLEAN_REQUEST, |kept: &mut Option<CleanRequest>| {
        if kept.as_ref().is_none_or(|kept| kept.server_id != request.server_id) {
            *kept = Some(request);
        }
    })
}
