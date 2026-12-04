use serde::Deserialize;

use super::task_notification::TaskNotification;
use super::task_progress::TaskProgress;
use super::task_started::TaskStarted;

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(tag = "subtype", rename_all = "snake_case")]
pub enum SystemMessage {
    TaskStarted(TaskStarted),
    TaskProgress(TaskProgress),
    TaskNotification(TaskNotification),
    #[serde(other)]
    Other,
}
