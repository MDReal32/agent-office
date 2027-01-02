use super::constants::POST_LOOK;
use super::post_due_notes::post_due_notes;
use crate::work::flow::work_tools::WorkTools;

/// Posts the notes for the owner in the office's chat for as long as the office runs, each when its
/// kind may be told.
pub async fn post_notes(tools: &WorkTools) {
    loop {
        if let Err(error) = post_due_notes(tools) {
            tracing::error!(%error, "the notes for the owner can't be posted");
        }
        let is_woken = tokio::time::timeout(POST_LOOK, tools.noted.notified()).await;
        drop(is_woken);
    }
}
