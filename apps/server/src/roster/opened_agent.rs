use serde::{Deserialize, Serialize};

use super::agent_changes::AgentChanges;

/// A saved agent as a form opened it, with the room its department sat in then.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct OpenedAgent {
    pub room_id: Option<String>,
    pub agent: AgentChanges,
}
