use serde::Serialize;

use super::roster_agent::RosterAgent;
use super::roster_room::RosterRoom;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Roster {
    pub rooms: Vec<RosterRoom>,
    pub agents: Vec<RosterAgent>,
    pub coordinator: String,
}
