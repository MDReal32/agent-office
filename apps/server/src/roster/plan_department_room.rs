use super::constants::{RESERVED_ROOM_IDS, ROOM_DEPARTMENTS_MAX};
use super::exceptions::department_taken::department_taken;
use super::exceptions::room_full::room_full;
use super::exceptions::room_id_reserved::room_id_reserved;
use super::roster_room::RosterRoom;
use crate::exceptions::http_exception::HttpException;

/// The room to write so an agent's department sits in the room picked for it: that room with the
/// department added, or a new room with it, and None when the department already sits in that room or
/// the agent has none. A department another room holds, a full room, or a room named like one of the
/// office's own, is refused.
pub fn plan_department_room(
    rooms: &[RosterRoom],
    room_id: Option<&str>,
    department: Option<&str>,
) -> Result<Option<RosterRoom>, HttpException> {
    let (Some(room_id), Some(department)) = (room_id, department) else {
        return Ok(None);
    };
    if RESERVED_ROOM_IDS.contains(&room_id) {
        return Err(room_id_reserved(room_id));
    }
    let holder = rooms
        .iter()
        .find(|room| room.departments.iter().any(|held| held == department));
    if let Some(holder) = holder {
        return if holder.id == room_id {
            Ok(None)
        } else {
            Err(department_taken(department, &holder.id))
        };
    }
    let mut departments = rooms
        .iter()
        .find(|room| room.id == room_id)
        .map(|room| room.departments.clone())
        .unwrap_or_default();
    if departments.len() >= ROOM_DEPARTMENTS_MAX {
        return Err(room_full(room_id));
    }
    departments.push(department.to_owned());

    Ok(Some(RosterRoom {
        id: room_id.to_owned(),
        departments,
    }))
}

#[cfg(test)]
mod tests {
    use super::plan_department_room;
    use crate::roster::roster_room::RosterRoom;

    fn room(id: &str, departments: &[&str]) -> RosterRoom {
        RosterRoom {
            id: id.to_owned(),
            departments: departments.iter().map(|department| (*department).to_owned()).collect(),
        }
    }

    #[test]
    fn adds_a_new_department_to_the_room_it_names_or_a_new_room_with_it() {
        let rooms = [room("engineering", &["frontend"])];

        assert_eq!(
            plan_department_room(&rooms, Some("engineering"), Some("qa")).unwrap(),
            Some(room("engineering", &["frontend", "qa"]))
        );
        assert_eq!(
            plan_department_room(&rooms, Some("testing"), Some("qa")).unwrap(),
            Some(room("testing", &["qa"]))
        );
    }

    #[test]
    fn changes_no_room_for_a_department_that_sits_in_it_already_or_an_agent_without_one() {
        let rooms = [room("engineering", &["frontend"])];

        assert_eq!(
            plan_department_room(&rooms, Some("engineering"), Some("frontend")).unwrap(),
            None
        );
        assert_eq!(plan_department_room(&rooms, None, None).unwrap(), None);
    }

    #[test]
    fn refuses_a_department_another_room_holds_and_the_offices_own_rooms() {
        let rooms = [room("engineering", &["frontend"])];

        assert!(plan_department_room(&rooms, Some("testing"), Some("frontend")).is_err());
        assert!(plan_department_room(&rooms, Some("lobby"), Some("qa")).is_err());
    }

    #[test]
    fn refuses_one_department_more_than_a_room_holds() {
        let departments: Vec<String> = (0..100).map(|number| format!("team-{number}")).collect();
        let full = RosterRoom {
            id: "engineering".to_owned(),
            departments,
        };

        assert!(plan_department_room(&[full], Some("engineering"), Some("qa")).is_err());
    }
}
