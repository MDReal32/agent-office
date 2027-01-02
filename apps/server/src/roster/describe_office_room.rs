use super::roster_room::RosterRoom;

pub fn describe_office_room(room: &RosterRoom) -> String {
    let departments = if room.departments.is_empty() {
        "no departments yet".to_owned()
    } else {
        room.departments.join(", ")
    };

    format!("- {}: {departments}", room.id)
}
