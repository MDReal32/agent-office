use super::constants::FULL_HOURS;
use super::full_hours::FullHours;
use crate::work::store::work_store_service::WorkStoreService;

/// The hours of full use the owner set before the office last closed, or none, which is the more careful.
pub fn read_full_hours(store: &WorkStoreService) -> FullHours {
    store
        .value(FULL_HOURS)
        .unwrap_or_else(|error| {
            tracing::error!(%error, "the hours of full use can't be read, so there are none");
            None
        })
        .unwrap_or_default()
}
