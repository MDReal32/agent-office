use serde::{Deserialize, Serialize};

use super::is_roster_id::is_roster_id;
use super::roster_agent::RosterAgent;
use super::roster_room::RosterRoom;
use crate::validation::validate::Validate;

/// An agent being shaped before it is saved, with the room its department belongs to: a room the
/// office has, or a new one created on save. `room_id` is None for an agent with no department, who
/// sits in the lobby.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AgentDraft {
    pub room_id: Option<String>,
    pub agent: RosterAgent,
}

impl AgentDraft {
    /// The draft with the text its author may pad trimmed.
    pub fn trimmed(self) -> Self {
        Self {
            agent: RosterAgent::with_changes(self.agent.id.clone(), self.agent.changes().trimmed()),
            ..self
        }
    }

    /// The draft trimmed and with its room settled: a department a room already holds keeps that
    /// room, whatever room the draft named, and an agent without a department has none.
    pub fn settled(self, rooms: &[RosterRoom]) -> Self {
        let Self { room_id, agent } = self.trimmed();
        let room_id = agent.department.as_ref().and_then(|department| {
            rooms
                .iter()
                .find(|room| room.departments.contains(department))
                .map(|room| room.id.clone())
                .or(room_id)
        });

        Self { room_id, agent }
    }
}

impl Validate for AgentDraft {
    fn validate(&self) -> Result<(), String> {
        if self.room_id.as_deref().is_some_and(|room_id| !is_roster_id(room_id)) {
            return Err("roomId: must be lowercase words joined by hyphens, at most 64 characters".to_owned());
        }

        self.agent.validate().map_err(|problem| format!("agent.{problem}"))
    }
}
