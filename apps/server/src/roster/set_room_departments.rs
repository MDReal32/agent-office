use yaml_edit::{Document, Mapping};

use super::constants::ROOMS_KEY;
use super::departments_node::departments_node;
use super::roster_room::RosterRoom;
use crate::exceptions::http_exception::HttpException;
use crate::exceptions::internal_server_error::internal_server_error;

/// Sets a room's departments in an `office.yml`, adding the room when it isn't there.
pub fn set_room_departments(document: &Document, room: &RosterRoom) -> Result<(), HttpException> {
    let root = document
        .as_mapping()
        .ok_or_else(|| internal_server_error("office.yml is no mapping"))?;
    let Some(rooms) = root.get_mapping(ROOMS_KEY) else {
        let rooms = Mapping::new();
        rooms.set(room.id.as_str(), departments_node(room));
        root.set(ROOMS_KEY, rooms);

        return Ok(());
    };
    rooms.set(room.id.as_str(), departments_node(room));

    Ok(())
}
