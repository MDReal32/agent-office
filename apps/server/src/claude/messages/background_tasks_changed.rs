use serde::Deserialize;

use super::background_task::BackgroundTask;

/// Every task running in the session's background now, replacing the list before it.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct BackgroundTasksChanged {
    pub tasks: Vec<BackgroundTask>,
}
