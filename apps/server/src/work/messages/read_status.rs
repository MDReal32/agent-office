use super::constants::STATUS_READING_TIMEOUT;
use super::describe_status::describe_status;
use crate::work::service::work_service::WorkService;

/// How everything is, or `project` alone, with the plan's usage as fresh as it can be had without a long wait.
pub async fn read_status(work: &WorkService, project: Option<&str>) -> rusqlite::Result<String> {
    if tokio::time::timeout(STATUS_READING_TIMEOUT, work.tools.usage.refresh())
        .await
        .is_err()
    {
        tracing::warn!("the plan's usage took too long to read for a status");
    }

    describe_status(work, project)
}
