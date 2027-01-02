use std::sync::Arc;

use super::activity_service::ActivityService;
use super::constants::SILENT_SESSIONS_CHECK_INTERVAL;

/// Ends, for as long as the office runs, the work of sessions that went silent. A session that was
/// killed can't report that it ended, and nobody would be free again until the office restarts.
pub async fn end_silent_sessions(activity: Arc<ActivityService>) {
    loop {
        tokio::time::sleep(SILENT_SESSIONS_CHECK_INTERVAL).await;
        activity.end_silent_sessions();
    }
}
