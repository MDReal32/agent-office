use serde::{Deserialize, Serialize};

use super::agent_changes::AgentChanges;
use super::check_picked_room::check_picked_room;
use super::opened_agent::OpenedAgent;
use crate::validation::validate::Validate;

/// An agent as its form saves it, with the room its department belongs to, as in `AgentDraft`.
/// `replaces` is the agent as the form opened it, so a save never undoes a change made meanwhile. It
/// is only compared, never written, so it is not checked: a file written by hand may break the rules.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AgentEdit {
    pub room_id: Option<String>,
    pub agent: AgentChanges,
    pub replaces: OpenedAgent,
}

impl Validate for AgentEdit {
    fn validate(&self) -> Result<(), String> {
        check_picked_room(self.room_id.as_deref())?;

        self.agent.validate()
    }
}
