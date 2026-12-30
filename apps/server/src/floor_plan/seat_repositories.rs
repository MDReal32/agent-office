use super::constants::LOBBY_ROOM_ID;
use super::floor_plan::FloorPlan;
use super::floor_plan_layout::FloorPlanLayout;
use super::place_agent::place_agent;
use super::read_repository_agents::read_repository_agents;
use super::room::Room;
use super::room_kind::RoomKind;
use super::sort_by_seating_order::sort_by_seating_order;
use crate::workspace::repository_id::repository_id;
use crate::workspace::repository_office::RepositoryOffice;

/// Gives a home's repository its own rooms and seats its agents there, as its own `office.yml` has them. Whoever
/// has no room there shares one that goes by the repository's name. Its coordinator sits elsewhere.
pub fn seat_repositories<'a>(plan: &mut FloorPlan, offices: impl IntoIterator<Item = &'a RepositoryOffice>) {
    for office in offices {
        let layout = FloorPlanLayout {
            rooms: office.config.rooms.clone(),
        };
        let mut seated: Vec<_> = read_repository_agents(office)
            .into_iter()
            .map(|agent| place_agent(&layout, agent))
            .collect();
        sort_by_seating_order(&layout, &mut seated);
        let has_common_room = seated.iter().any(|occupant| occupant.room_id == LOBBY_ROOM_ID);
        let rooms = layout
            .rooms
            .keys()
            .map(String::as_str)
            .chain(has_common_room.then_some(LOBBY_ROOM_ID))
            .map(|id| Room {
                id: repository_id(&office.name, id),
                kind: RoomKind::Department,
            });
        let after_departments = plan
            .rooms
            .iter()
            .position(|room| room.kind != RoomKind::Department)
            .unwrap_or(plan.rooms.len());
        plan.rooms.splice(after_departments..after_departments, rooms);
        for mut occupant in seated {
            occupant.id = repository_id(&office.name, &occupant.id);
            occupant.room_id = repository_id(&office.name, &occupant.room_id);
            occupant.repository = Some(office.name.clone());
            plan.occupants.push(occupant);
        }
    }
}
