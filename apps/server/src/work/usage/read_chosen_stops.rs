use super::chosen_stops::ChosenStops;
use super::constants::CHOSEN_STOPS;
use crate::work::store::work_store_service::WorkStoreService;

/// The stops the owner chose before the office last closed. Without them the usual ones count, which are
/// the more careful.
pub fn read_chosen_stops(store: &WorkStoreService) -> ChosenStops {
    store
        .value(CHOSEN_STOPS)
        .unwrap_or_else(|error| {
            tracing::error!(%error, "the chosen stops can't be read, so the usual ones count");
            None
        })
        .unwrap_or_default()
}
