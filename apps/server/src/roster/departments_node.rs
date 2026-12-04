use yaml_edit::Sequence;

use super::roster_room::RosterRoom;

/// A room's departments as a flow sequence, `[pm, ba]`, as setup writes them.
pub fn departments_node(room: &RosterRoom) -> Sequence {
    let departments = Sequence::new_flow();
    for department in &room.departments {
        departments.push(department.as_str());
    }

    departments
}
