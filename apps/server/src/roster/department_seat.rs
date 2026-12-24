use super::roster_room::RosterRoom;

/// The room an agent's department belongs to, as the agent's form has it: None for the lobby.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DepartmentSeat<'a> {
    pub room_id: Option<&'a str>,
    pub department: Option<&'a str>,
}

impl DepartmentSeat<'_> {
    pub fn is_in(&self, rooms: &[RosterRoom]) -> bool {
        let holder = self.department.and_then(|department| {
            rooms
                .iter()
                .find(|room| room.departments.iter().any(|held| held == department))
        });

        holder.map(|room| room.id.as_str()) == self.room_id
    }
}

#[cfg(test)]
mod tests {
    use super::DepartmentSeat;
    use crate::roster::roster_room::RosterRoom;

    fn is_in(room_id: Option<&str>, department: Option<&str>) -> bool {
        let rooms = [RosterRoom {
            id: "lab".to_owned(),
            departments: vec!["qa".to_owned()],
        }];

        DepartmentSeat { room_id, department }.is_in(&rooms)
    }

    #[test]
    fn tells_a_seat_the_rooms_still_have_from_one_they_lost() {
        assert!(is_in(Some("lab"), Some("qa")));
        assert!(is_in(None, Some("design")));
        assert!(is_in(None, None));
        assert!(!is_in(Some("lab"), Some("design")));
        assert!(!is_in(Some("studio"), Some("qa")));
        assert!(!is_in(None, Some("qa")));
    }
}
