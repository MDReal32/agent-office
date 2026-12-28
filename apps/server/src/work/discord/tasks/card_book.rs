use indexmap::IndexMap;
use serde::{Deserialize, Serialize};

use super::task_card::TaskCard;

/// The messages of the tasks that aren't over, by the feature's number.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct CardBook {
    pub server_id: String,
    /// None is one the owner deleted, which stays deleted.
    pub cards: IndexMap<i64, Option<TaskCard>>,
}

impl CardBook {
    /// The feature whose message this is.
    pub fn feature_of(&self, message_id: &str) -> Option<i64> {
        self.cards
            .iter()
            .find(|(_, card)| card.as_ref().is_some_and(|card| card.message_id == message_id))
            .map(|(&feature_id, _)| feature_id)
    }
}
