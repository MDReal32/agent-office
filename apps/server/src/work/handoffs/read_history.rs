use super::handoff_writer::HandoffWriter;
use super::task_history::TaskHistory;
use crate::work::store::handoff_store_service::HandoffStoreService;

pub fn read_history(store: &HandoffStoreService, writer: HandoffWriter) -> rusqlite::Result<TaskHistory> {
    let summaries = store.summaries(writer)?;
    let last_summed_up = summaries.last().map_or(0, |summary| summary.last_handoff_id);

    Ok(TaskHistory {
        handoffs: store.handoffs_after(writer, last_summed_up)?,
        summaries,
    })
}
