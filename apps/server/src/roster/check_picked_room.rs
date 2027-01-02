use super::is_roster_id::is_roster_id;

/// Why the room picked for an agent can't be one; None picks no room.
pub fn check_picked_room(room_id: Option<&str>) -> Result<(), String> {
    if room_id.is_some_and(|room_id| !is_roster_id(room_id)) {
        return Err("roomId: must be lowercase words joined by hyphens, at most 64 characters".to_owned());
    }

    Ok(())
}
