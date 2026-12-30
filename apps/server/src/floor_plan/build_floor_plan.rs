use super::constants::{FOUNDERS_ROOM_ID, LOBBY_ROOM_ID};
use super::floor_plan::FloorPlan;
use super::floor_plan_layout::FloorPlanLayout;
use super::person::Person;
use super::place_agent::place_agent;
use super::room::Room;
use super::room_kind::RoomKind;
use super::sort_by_seating_order::sort_by_seating_order;
use super::workspace_agent::WorkspaceAgent;

/// Every room of the workspace is drawn, also one that holds nobody yet. The coordinator is always
/// seated first, though it may have no agent file; one that has the coordinator's name is left out,
/// since `coordinator` already holds what it says. `assistant` is the person every
/// Claude Code session outside the office is played as.
pub fn build_floor_plan(
    layout: &FloorPlanLayout,
    coordinator: WorkspaceAgent,
    agents: Vec<WorkspaceAgent>,
    assistant: Option<Person>,
) -> FloorPlan {
    let mut rooms: Vec<Room> = layout
        .rooms
        .keys()
        .map(|id| Room {
            id: id.clone(),
            kind: RoomKind::Department,
        })
        .collect();
    rooms.push(Room {
        id: FOUNDERS_ROOM_ID.to_owned(),
        kind: RoomKind::Founders,
    });
    rooms.push(Room {
        id: LOBBY_ROOM_ID.to_owned(),
        kind: RoomKind::Lobby,
    });
    let coordinator_id = coordinator.id.clone();
    let mut seated: Vec<_> = agents
        .into_iter()
        .filter(|agent| agent.id != coordinator_id)
        .map(|agent| place_agent(layout, agent))
        .collect();
    sort_by_seating_order(layout, &mut seated);
    let mut occupants = vec![place_agent(layout, coordinator)];
    occupants.extend(seated);

    FloorPlan {
        rooms,
        occupants,
        coordinator: coordinator_id,
        assistant,
        present: Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use indexmap::IndexMap;

    use super::build_floor_plan;
    use crate::floor_plan::floor_plan_layout::FloorPlanLayout;
    use crate::floor_plan::gender::Gender;
    use crate::floor_plan::hair_style::HairStyle;
    use crate::floor_plan::occupant::Occupant;
    use crate::floor_plan::occupant_kind::OccupantKind;
    use crate::floor_plan::person::Person;
    use crate::floor_plan::person_look::PersonLook;
    use crate::floor_plan::workspace_agent::WorkspaceAgent;

    fn layout(rooms: &[(&str, &[&str])]) -> FloorPlanLayout {
        FloorPlanLayout {
            rooms: rooms
                .iter()
                .map(|(room, departments)| {
                    (
                        (*room).to_owned(),
                        departments.iter().map(|department| (*department).to_owned()).collect(),
                    )
                })
                .collect::<IndexMap<_, _>>(),
        }
    }

    fn office_layout() -> FloorPlanLayout {
        layout(&[
            ("management", &["pm", "po", "ba", "hr"]),
            ("engineering", &["programming", "qa", "cyber-security", "docs"]),
            ("systems", &["architect", "devops"]),
        ])
    }

    fn agent(id: &str, department: Option<&str>) -> WorkspaceAgent {
        WorkspaceAgent {
            id: id.to_owned(),
            department: department.map(str::to_owned),
            person: None,
        }
    }

    fn coordinator() -> WorkspaceAgent {
        agent("pm-coordinator", Some("pm"))
    }

    fn rashad() -> Person {
        Person {
            name: "Rashad".to_owned(),
            gender: Gender::Male,
            look: PersonLook {
                skin: "#c98e64".to_owned(),
                hair: HairStyle::Short,
                hair_color: "#1c1410".to_owned(),
                top: "#0f766e".to_owned(),
                bottom: "#1e293b".to_owned(),
                glasses: false,
                beard: true,
            },
        }
    }

    fn seated(id: &str, room_id: &str, department: Option<&str>) -> Occupant {
        Occupant {
            id: id.to_owned(),
            kind: OccupantKind::Agent,
            room_id: room_id.to_owned(),
            department: department.map(str::to_owned),
            person: None,
            hiring: None,
            coordination: None,
            repository: None,
        }
    }

    #[test]
    fn draws_the_workspace_rooms_in_order_an_empty_one_too_then_the_founders_room_and_the_lobby() {
        let mut rooms = office_layout();
        rooms.rooms.insert("lab".to_owned(), Vec::new());

        let plan = build_floor_plan(&rooms, coordinator(), vec![], None);

        let room_ids: Vec<_> = plan.rooms.iter().map(|room| room.id.as_str()).collect();
        assert_eq!(
            room_ids,
            ["management", "engineering", "systems", "lab", "founders", "lobby"]
        );
    }

    #[test]
    fn seats_each_agent_in_the_room_of_its_department_or_the_lobby() {
        let plan = build_floor_plan(
            &office_layout(),
            coordinator(),
            vec![
                agent("po-proxy", Some("po")),
                agent("qa-e2e", Some("qa")),
                agent("counsel", Some("legal")),
                agent("helper", None),
            ],
            None,
        );

        assert!(plan.occupants.contains(&seated("po-proxy", "management", Some("po"))));
        assert!(plan.occupants.contains(&seated("qa-e2e", "engineering", Some("qa"))));
        assert!(plan.occupants.contains(&seated("counsel", "lobby", Some("legal"))));
        assert!(plan.occupants.contains(&seated("helper", "lobby", None)));
    }

    #[test]
    fn always_seats_the_coordinator_first_once_and_leaves_the_founders_room_empty() {
        let plan = build_floor_plan(
            &office_layout(),
            coordinator(),
            vec![agent("pm-coordinator", Some("qa")), agent("ba-assistant", Some("ba"))],
            None,
        );

        assert_eq!(plan.occupants[0], seated("pm-coordinator", "management", Some("pm")));
        assert_eq!(
            plan.occupants
                .iter()
                .filter(|occupant| occupant.id == "pm-coordinator")
                .count(),
            1
        );
        assert!(!plan.occupants.iter().any(|occupant| occupant.room_id == "founders"));
        assert_eq!(plan.coordinator, "pm-coordinator");
    }

    #[test]
    fn seats_a_coordinator_without_a_department_in_the_lobby() {
        let plan = build_floor_plan(&office_layout(), agent("lead", None), vec![], None);

        assert_eq!(plan.occupants, vec![seated("lead", "lobby", None)]);
    }

    #[test]
    fn gives_each_agent_and_the_coordinator_the_person_they_are_played_as() {
        let aysel = Person {
            name: "Aysel".to_owned(),
            gender: Gender::Female,
            ..rashad()
        };
        let po_proxy = WorkspaceAgent {
            person: Some(rashad()),
            ..agent("po-proxy", Some("po"))
        };
        let played_coordinator = WorkspaceAgent {
            person: Some(aysel.clone()),
            ..coordinator()
        };

        let plan = build_floor_plan(
            &office_layout(),
            played_coordinator,
            vec![po_proxy, agent("helper", None)],
            None,
        );

        let person_of = |id: &str| {
            plan.occupants
                .iter()
                .find(|occupant| occupant.id == id)
                .unwrap()
                .person
                .clone()
        };
        assert_eq!(person_of("po-proxy"), Some(rashad()));
        assert_eq!(person_of("pm-coordinator"), Some(aysel));
        assert_eq!(person_of("helper"), None);
    }

    #[test]
    fn seats_each_department_in_a_room_together_in_the_order_the_room_lists_them() {
        let plan = build_floor_plan(
            &office_layout(),
            coordinator(),
            vec![
                agent("docs-writer", Some("docs")),
                agent("programming-backend", Some("programming")),
                agent("qa-e2e", Some("qa")),
                agent("programming-frontend", Some("programming")),
            ],
            None,
        );

        let engineering: Vec<_> = plan
            .occupants
            .iter()
            .filter(|occupant| occupant.room_id == "engineering")
            .map(|occupant| occupant.id.as_str())
            .collect();
        assert_eq!(
            engineering,
            ["programming-backend", "programming-frontend", "qa-e2e", "docs-writer"]
        );
    }
}
