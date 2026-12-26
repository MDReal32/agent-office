use indexmap::IndexMap;
use serde::{Deserialize, Serialize};

/// What the office knows of the threads in the owner's server.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ThreadBook {
    /// The channel the threads are in. Another one starts without threads.
    pub channel_id: String,
    /// Each feature's thread, or None for one the owner deleted, which stays deleted.
    pub threads: IndexMap<i64, Option<String>>,
    /// The last word that was gone by.
    pub shown: i64,
    /// The feature whose thread was asked for without an answer yet.
    pub making: Option<i64>,
    /// The word that was sent without an answer yet.
    pub sending: Option<i64>,
}

impl ThreadBook {
    pub fn feature_of(&self, thread_id: &str) -> Option<i64> {
        self.threads
            .iter()
            .find(|(_, thread)| thread.as_deref() == Some(thread_id))
            .map(|(&feature_id, _)| feature_id)
    }
}
