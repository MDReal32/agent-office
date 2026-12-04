use serde::Serialize;

use super::occupant::Occupant;
use super::person::Person;
use super::room::Room;

/// `coordinator` is the id of the agent the chat talks to when it addresses no one. `assistant` is
/// the person every Claude Code session outside the office is played as. `present` holds the desk ids
/// of the founders who have the office page open now; every other founder's desk stands empty.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FloorPlan {
    pub rooms: Vec<Room>,
    pub occupants: Vec<Occupant>,
    pub coordinator: String,
    pub assistant: Option<Person>,
    pub present: Vec<String>,
}
