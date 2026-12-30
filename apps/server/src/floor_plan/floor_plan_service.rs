use std::collections::VecDeque;
use std::sync::{Mutex, PoisonError};

use super::constants::{FOUNDERS_ROOM_ID, LOBBY_ROOM_ID};
use super::floor_plan::FloorPlan;
use super::floor_plan_state::FloorPlanState;
use super::occupant::Occupant;
use super::occupant_ids::occupant_ids;
use super::occupant_kind::OccupantKind;
use super::seating::Seating;
use crate::workspace::repository_id::repository_id;

/// Holds the floor plan: the workspace's rooms and agents, everyone the office seated since, and who
/// is present.
#[derive(Debug)]
pub struct FloorPlanService {
    state: Mutex<FloorPlanState>,
}

impl FloorPlanService {
    pub fn new(plan: FloorPlan) -> Self {
        Self {
            state: Mutex::new(FloorPlanState {
                furnished_ids: occupant_ids(&plan),
                visitors: VecDeque::new(),
                plan,
            }),
        }
    }

    pub fn current(&self) -> FloorPlan {
        self.lock().plan.clone()
    }

    /// Swaps in the workspace's rooms and agents as they are now, keeping everyone the office seated
    /// since, such as the founders and the sessions outside the office, and who is present.
    pub fn refurnish(&self, plan: FloorPlan) {
        let mut state = self.lock();
        let plan_ids = occupant_ids(&plan);
        let seated_since: Vec<Occupant> = state
            .plan
            .occupants
            .iter()
            .filter(|occupant| !state.furnished_ids.contains(&occupant.id) && !plan_ids.contains(&occupant.id))
            .cloned()
            .collect();
        let present = std::mem::take(&mut state.plan.present);
        let mut occupants = plan.occupants;
        occupants.extend(seated_since);
        state.plan = FloorPlan {
            occupants,
            present,
            ..plan
        };
        state.visitors.retain(|visitor| !plan_ids.contains(visitor));
        state.furnished_ids = plan_ids;
    }

    /// The repository of a home that whoever sits at the desk belongs to.
    pub fn repository_of(&self, desk_id: &str) -> Option<String> {
        let state = self.lock();
        let seated = state.plan.occupants.iter().find(|occupant| occupant.id == desk_id)?;

        seated
            .repository
            .clone()
            .or_else(|| seated.coordination.as_ref()?.repository.clone())
    }

    /// Seats an agent that `lead_id` started, who in a home's repository starts the agents of that repository.
    pub fn seat_beside(&self, lead_id: &str, agent_name: &str) -> Seating {
        let colleague = self
            .repository_of(lead_id)
            .map(|repository| repository_id(&repository, agent_name))
            .filter(|desk_id| self.repository_of(desk_id).is_some());

        self.seat(colleague.as_deref().unwrap_or(agent_name))
    }

    /// An agent the roster did not list, such as one a plugin added mid-session, is given a desk in
    /// the lobby instead of being dropped, so every agent that works is seen working.
    pub fn seat(&self, agent_name: &str) -> Seating {
        self.seat_visitor(agent_name, |_| Occupant {
            id: agent_name.to_owned(),
            kind: OccupantKind::Agent,
            room_id: LOBBY_ROOM_ID.to_owned(),
            department: None,
            person: None,
            hiring: None,
            coordination: None,
            repository: None,
        })
    }

    /// A Claude Code session outside the office is the founders' assistant at work, so it gets a desk
    /// of its own in the coordinator's room, played by the assistant's person.
    pub fn seat_session(&self, desk_id: &str) -> Seating {
        self.seat_visitor(desk_id, |plan| Occupant {
            id: desk_id.to_owned(),
            kind: OccupantKind::Agent,
            room_id: plan
                .occupants
                .iter()
                .find(|occupant| occupant.id == plan.coordinator)
                .map_or_else(|| LOBBY_ROOM_ID.to_owned(), |coordinator| coordinator.room_id.clone()),
            department: None,
            person: plan.assistant.clone(),
            hiring: None,
            coordination: None,
            repository: None,
        })
    }

    /// A founder signed in to the office gets a desk of their own in the founders' room the first
    /// time they enter it, and keeps it until the office restarts, empty while they are away.
    pub fn seat_founder(&self, desk_id: &str) -> Seating {
        self.seat_once(desk_id, |_| Occupant {
            id: desk_id.to_owned(),
            kind: OccupantKind::Person,
            room_id: FOUNDERS_ROOM_ID.to_owned(),
            department: None,
            person: None,
            hiring: None,
            coordination: None,
            repository: None,
        })
    }

    /// Takes away the desk of someone the office seated, and answers whether they had one. A desk the
    /// workspace itself describes stays.
    pub fn clear_desk(&self, desk_id: &str) -> bool {
        let mut state = self.lock();
        if state.furnished_ids.contains(desk_id) {
            return false;
        }
        state.visitors.retain(|visitor| visitor != desk_id);
        let desks = state.plan.occupants.len();
        state.plan.occupants.retain(|occupant| occupant.id != desk_id);

        state.plan.occupants.len() < desks
    }

    pub fn set_present(&self, desk_id: &str, present: bool) {
        let mut state = self.lock();
        state.plan.present.retain(|id| id != desk_id);
        if present {
            state.plan.present.push(desk_id.to_owned());
        }
    }

    /// Seats someone the workspace doesn't describe and who didn't sign in, so anything running on this
    /// machine may bring any number of them: they share `VISITOR_DESKS_MAX` desks.
    fn seat_visitor(&self, id: &str, new_occupant: impl FnOnce(&FloorPlan) -> Occupant) -> Seating {
        let mut state = self.lock();
        let mut seating = Self::seat_in(&mut state, id, new_occupant);
        if seating.arrived {
            seating.made_room = state.add_visitor(id);
        } else {
            state.note_visitor(id);
        }

        seating
    }

    fn seat_once(&self, id: &str, new_occupant: impl FnOnce(&FloorPlan) -> Occupant) -> Seating {
        Self::seat_in(&mut self.lock(), id, new_occupant)
    }

    fn seat_in(state: &mut FloorPlanState, id: &str, new_occupant: impl FnOnce(&FloorPlan) -> Occupant) -> Seating {
        if let Some(seated) = state.plan.occupants.iter().find(|occupant| occupant.id == id) {
            return Seating {
                occupant: seated.clone(),
                arrived: false,
                made_room: None,
            };
        }
        let occupant = new_occupant(&state.plan);
        state.plan.occupants.push(occupant.clone());

        Seating {
            occupant,
            arrived: true,
            made_room: None,
        }
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, FloorPlanState> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[cfg(test)]
mod tests {
    use indexmap::IndexMap;

    use super::FloorPlanService;
    use crate::floor_plan::build_floor_plan::build_floor_plan;
    use crate::floor_plan::constants::VISITOR_DESKS_MAX;
    use crate::floor_plan::floor_plan_layout::FloorPlanLayout;
    use crate::floor_plan::gender::Gender;
    use crate::floor_plan::hair_style::HairStyle;
    use crate::floor_plan::occupant::Occupant;
    use crate::floor_plan::occupant_kind::OccupantKind;
    use crate::floor_plan::person::Person;
    use crate::floor_plan::person_look::PersonLook;
    use crate::floor_plan::workspace_agent::WorkspaceAgent;

    fn layout(extra: Option<(&str, &str)>) -> FloorPlanLayout {
        let mut rooms = IndexMap::new();
        rooms.insert("management".to_owned(), vec!["pm".to_owned()]);
        rooms.insert("engineering".to_owned(), vec!["qa".to_owned()]);
        if let Some((room, department)) = extra {
            rooms.insert(room.to_owned(), vec![department.to_owned()]);
        }
        FloorPlanLayout { rooms }
    }

    fn agent(id: &str, department: &str) -> WorkspaceAgent {
        WorkspaceAgent {
            id: id.to_owned(),
            department: Some(department.to_owned()),
            person: None,
        }
    }

    fn furnished_service() -> FloorPlanService {
        FloorPlanService::new(build_floor_plan(
            &layout(None),
            agent("pm-coordinator", "pm"),
            vec![agent("qa-e2e", "qa")],
            None,
        ))
    }

    fn ids(service: &FloorPlanService) -> Vec<String> {
        service
            .current()
            .occupants
            .into_iter()
            .map(|occupant| occupant.id)
            .collect()
    }

    fn occupant(id: &str, kind: OccupantKind, room_id: &str, department: Option<&str>) -> Occupant {
        Occupant {
            id: id.to_owned(),
            kind,
            room_id: room_id.to_owned(),
            department: department.map(str::to_owned),
            person: None,
            hiring: None,
            coordination: None,
            repository: None,
        }
    }

    #[test]
    fn finds_an_agent_already_on_the_plan() {
        let seating = furnished_service().seat("qa-e2e");

        assert_eq!(
            seating.occupant,
            occupant("qa-e2e", OccupantKind::Agent, "engineering", Some("qa"))
        );
        assert!(!seating.arrived);
    }

    #[test]
    fn gives_an_unknown_agent_a_lobby_desk_once_and_keeps_it_there() {
        let service = furnished_service();

        let seating = service.seat("some-plugin-agent");

        assert_eq!(
            seating.occupant,
            occupant("some-plugin-agent", OccupantKind::Agent, "lobby", None)
        );
        assert!(seating.arrived);
        assert!(!service.seat("some-plugin-agent").arrived);
        assert_eq!(ids(&service).iter().filter(|id| *id == "some-plugin-agent").count(), 1);
    }

    #[test]
    fn seats_each_founder_at_a_desk_of_their_own_in_the_founders_room_once() {
        let service = furnished_service();

        let seating = service.seat_founder("founder-octocat");

        assert_eq!(
            seating.occupant,
            occupant("founder-octocat", OccupantKind::Person, "founders", None)
        );
        assert!(seating.arrived);
        assert!(!service.seat_founder("founder-octocat").arrived);
        assert!(service.seat_founder("founder-hubot").arrived);
        let founders: Vec<_> = service
            .current()
            .occupants
            .into_iter()
            .filter(|occupant| occupant.room_id == "founders")
            .map(|occupant| occupant.id)
            .collect();
        assert_eq!(founders, ["founder-octocat", "founder-hubot"]);
    }

    #[test]
    fn keeps_who_is_present_apart_from_who_has_a_desk() {
        let service = furnished_service();
        service.seat_founder("founder-octocat");

        service.set_present("founder-octocat", true);
        service.set_present("founder-hubot", true);
        service.set_present("founder-octocat", true);
        assert_eq!(service.current().present, ["founder-hubot", "founder-octocat"]);

        service.set_present("founder-octocat", false);
        assert_eq!(service.current().present, ["founder-hubot"]);
        assert!(ids(&service).contains(&"founder-octocat".to_owned()));
    }

    #[test]
    fn seats_a_session_at_a_desk_of_its_own_in_the_coordinator_room_played_by_the_assistant() {
        let assistant = Person {
            name: "Nurlan".to_owned(),
            gender: Gender::Male,
            look: PersonLook {
                skin: "#d8a47f".to_owned(),
                hair: HairStyle::Curly,
                hair_color: "#2b1b12".to_owned(),
                top: "#d97757".to_owned(),
                bottom: "#334155".to_owned(),
                glasses: false,
                beard: false,
            },
        };
        let service = FloorPlanService::new(build_floor_plan(
            &layout(None),
            agent("pm-coordinator", "pm"),
            vec![],
            Some(assistant.clone()),
        ));

        let seating = service.seat_session("session-464ad7ab");

        assert_eq!(
            seating.occupant,
            Occupant {
                person: Some(assistant),
                ..occupant("session-464ad7ab", OccupantKind::Agent, "management", None)
            }
        );
        assert!(seating.arrived);
        assert!(!service.seat_session("session-464ad7ab").arrived);
    }

    #[test]
    fn clears_the_desk_of_a_session_but_never_one_the_workspace_describes() {
        let service = furnished_service();
        service.seat_session("session-464ad7ab");

        assert!(service.clear_desk("session-464ad7ab"));
        assert!(!service.clear_desk("session-464ad7ab"));
        assert!(!service.clear_desk("qa-e2e"));
        assert_eq!(ids(&service), ["pm-coordinator", "qa-e2e"]);
    }

    #[test]
    fn gives_a_visitor_too_many_the_desk_of_the_one_that_showed_no_work_the_longest() {
        let service = furnished_service();
        service.seat_founder("founder-octocat");
        service.seat_session("session-464ad7ab");
        for index in 1..VISITOR_DESKS_MAX {
            assert_eq!(service.seat(&format!("visitor-{index}")).made_room, None);
        }
        assert!(!service.seat_session("session-464ad7ab").arrived);

        let seating = service.seat("one-too-many");

        assert!(seating.arrived);
        assert_eq!(seating.made_room.as_deref(), Some("visitor-1"));
        let seated = ids(&service);
        assert_eq!(seated.len(), 3 + VISITOR_DESKS_MAX);
        assert!(!seated.contains(&"visitor-1".to_owned()));
        for id in [
            "qa-e2e",
            "founder-octocat",
            "session-464ad7ab",
            "visitor-2",
            "one-too-many",
        ] {
            assert!(seated.contains(&id.to_owned()), "{id}");
        }
        assert!(service.clear_desk("visitor-2"));
        assert_eq!(service.seat("visitor-1").made_room, None);
        assert_eq!(service.seat("qa-e2e").made_room, None);
    }

    #[test]
    fn swaps_in_the_new_rooms_and_agents_keeping_everyone_seated_since_and_who_is_present() {
        let service = furnished_service();
        service.seat_founder("founder-octocat");
        service.seat("some-plugin-agent");
        service.set_present("founder-octocat", true);

        service.refurnish(build_floor_plan(
            &layout(Some(("lab", "research"))),
            agent("pm-coordinator", "pm"),
            vec![agent("researcher", "research")],
            None,
        ));

        let rooms: Vec<_> = service.current().rooms.into_iter().map(|room| room.id).collect();
        assert_eq!(rooms, ["management", "engineering", "lab", "founders", "lobby"]);
        assert_eq!(
            ids(&service),
            ["pm-coordinator", "researcher", "founder-octocat", "some-plugin-agent"]
        );
        assert_eq!(service.current().present, ["founder-octocat"]);
    }

    #[test]
    fn drops_an_agent_the_workspace_removed_and_seats_it_again_only_when_it_returns() {
        let service = furnished_service();

        service.refurnish(build_floor_plan(
            &layout(None),
            agent("pm-coordinator", "pm"),
            vec![],
            None,
        ));
        assert_eq!(ids(&service), ["pm-coordinator"]);

        service.refurnish(build_floor_plan(
            &layout(None),
            agent("pm-coordinator", "pm"),
            vec![agent("qa-e2e", "qa")],
            None,
        ));
        assert_eq!(ids(&service), ["pm-coordinator", "qa-e2e"]);
    }
}
