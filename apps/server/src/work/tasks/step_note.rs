use serde::{Deserialize, Serialize};

/// What an agent leaves for whoever goes on with its task.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct StepNote {
    #[serde(default)]
    pub done: String,
    #[serde(default)]
    pub next: String,
    #[serde(default)]
    pub failed_attempts: String,
}
