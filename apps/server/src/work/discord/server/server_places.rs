use indexmap::IndexMap;
use serde::{Deserialize, Serialize};

/// What the office made in the owner's server, so it finds it again when it was renamed.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ServerPlaces {
    pub server_id: String,
    /// The text channel with one thread per task.
    pub tasks_channel: Option<String>,
    /// The forum with one post per idea.
    pub ideas_channel: Option<String>,
    /// The role to call each part of the work by.
    pub roles: IndexMap<String, String>,
}
