use serde::Serialize;

use super::room_kind::RoomKind;

/// A department room is one of the workspace's rooms and holds the agents of the departments it
/// lists, the founders' room holds people, and the lobby holds every agent whose department has no
/// room, such as Claude Code's own Explore when it works.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Room {
    pub id: String,
    pub kind: RoomKind,
}
