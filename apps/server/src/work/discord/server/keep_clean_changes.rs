use super::clean_report::CleanReport;
use super::clean_request::CleanRequest;
use super::constants::CLEAN_REQUEST;
use crate::work::store::work_store_service::WorkStoreService;

/// Keeps what a clean changed in a server so far with the owner's wish for it. So they hear of all of it
/// in the end, also when the office stops in the middle of the clean. A clean nobody asked for keeps
/// nothing.
pub fn keep_clean_changes(store: &WorkStoreService, server_id: &str, changed: &CleanReport) -> rusqlite::Result<()> {
    store.change_value(CLEAN_REQUEST, |kept: &mut Option<CleanRequest>| {
        if let Some(request) = kept.as_mut().filter(|request| request.server_id == server_id) {
            request.changed = changed.clone();
        }
    })
}
