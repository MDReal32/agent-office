use super::constants::PROJECT_QUEUES;
use super::project_queues::ProjectQueues;
use crate::work::store::work_store_service::WorkStoreService;

/// Keeps that the owner wrote about this project last, so its queue goes first.
pub fn note_messaged(store: &WorkStoreService, project: &str) -> rusqlite::Result<()> {
    store.change_value(PROJECT_QUEUES, |queues: &mut ProjectQueues| {
        queues.messaged = Some(project.to_owned());
    })
}
