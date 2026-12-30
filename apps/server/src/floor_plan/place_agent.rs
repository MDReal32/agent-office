use super::constants::LOBBY_ROOM_ID;
use super::floor_plan_layout::FloorPlanLayout;
use super::occupant::Occupant;
use super::occupant_kind::OccupantKind;
use super::room_of_department::room_of_department;
use super::workspace_agent::WorkspaceAgent;

/// An agent at a desk in the room that holds its department, or in the lobby when none does.
pub fn place_agent(layout: &FloorPlanLayout, agent: WorkspaceAgent) -> Occupant {
    let room_id = agent
        .department
        .as_deref()
        .and_then(|department| room_of_department(layout, department))
        .unwrap_or(LOBBY_ROOM_ID);

    Occupant {
        id: agent.id,
        kind: OccupantKind::Agent,
        room_id: room_id.to_owned(),
        department: agent.department,
        person: agent.person,
        hiring: None,
        coordination: None,
        repository: None,
    }
}
