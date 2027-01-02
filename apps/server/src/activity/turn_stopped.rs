use serde::Deserialize;

use super::activity_source::ActivitySource;

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct TurnStopped {
    #[serde(flatten)]
    pub source: ActivitySource,
    pub last_assistant_message: Option<String>,
}
