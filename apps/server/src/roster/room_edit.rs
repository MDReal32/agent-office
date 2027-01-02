use serde::{Deserialize, Serialize};

use super::roster_room::RosterRoom;
use crate::validation::validate::Validate;

/// A room as its form saves it. `replaces` is the room as the form opened it, so a save never undoes
/// a change made meanwhile. It is only compared, never written, so it is not checked.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RoomEdit {
    pub room: RosterRoom,
    pub replaces: RosterRoom,
}

impl Validate for RoomEdit {
    fn validate(&self) -> Result<(), String> {
        self.room.validate()
    }
}
