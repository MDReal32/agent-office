use super::build_floor_plan::build_floor_plan;
use super::floor_plan::FloorPlan;
use super::floor_plan_error::FloorPlanError;
use super::floor_plan_layout::FloorPlanLayout;
use super::mark_waiting_hires::mark_waiting_hires;
use super::read_only_coordinator_person::read_only_coordinator_person;
use super::read_person::read_person;
use super::read_workspace_agents::read_workspace_agents;
use super::seat_coordinators::seat_coordinators;
use super::seat_repositories::seat_repositories;
use super::workspace_agent::WorkspaceAgent;
use crate::hiring::hire::Hire;
use crate::workspace::load_office_config::load_office_config;
use crate::workspace::office_layout::OfficeLayout;
use crate::workspace::read_home_offices::read_home_offices;

/// The floor plan as the workspace describes it on disk now, in its `office.yml` and its agent files,
/// so a change to either shows without restarting the office. An agent whose pull request is still open
/// is seated too, in the room the pull request gives it, until its file is in the workspace. The repositories
/// of a home bring the rooms and agents of their own offices.
pub fn load_floor_plan(layout: &OfficeLayout, hires: Vec<Hire>) -> Result<FloorPlan, FloorPlanError> {
    let home = &layout.root;
    let workspace_root = &layout.workspace_root;
    let config = load_office_config(&layout.config_file)?;
    let mut agents = read_workspace_agents(&workspace_root.join(&config.agents))?;
    let waiting: Vec<Hire> = hires
        .into_iter()
        .filter(|hire| !agents.iter().any(|agent| agent.id == hire.agent.id))
        .collect();
    let read_person_at = |person: Option<&String>| {
        person
            .map(|path| read_person(&workspace_root.join(path)))
            .transpose()
            .map(Option::flatten)
    };
    let described = agents.iter().find(|agent| agent.id == config.coordinator.agent);
    let coordinator = WorkspaceAgent {
        id: config.coordinator.agent.clone(),
        department: config
            .coordinator
            .department
            .clone()
            .or_else(|| described.and_then(|agent| agent.department.clone())),
        person: read_person_at(config.coordinator.person.as_ref())?
            .or_else(|| described.and_then(|agent| agent.person.clone()))
            .or_else(|| read_only_coordinator_person(home, &config)),
    };
    let assistant = read_person_at(config.assistant.person.as_ref())?;
    let mut layout = FloorPlanLayout {
        rooms: config.rooms.clone(),
    };
    for room in waiting.iter().filter_map(|hire| hire.room.as_ref()) {
        let departments = layout.rooms.entry(room.id.clone()).or_default();
        for department in &room.departments {
            if !departments.contains(department) {
                departments.push(department.clone());
            }
        }
    }
    agents.extend(waiting.iter().map(|hire| WorkspaceAgent {
        id: hire.agent.id.clone(),
        department: hire.agent.department.clone(),
        person: hire.agent.person.clone(),
    }));
    let mut plan = build_floor_plan(&layout, coordinator, agents, assistant);
    let offices = read_home_offices(home, &config);
    seat_coordinators(&mut plan, &offices, &config);
    seat_repositories(&mut plan, offices.offices.iter().map(AsRef::as_ref));
    mark_waiting_hires(&mut plan, &waiting);

    Ok(plan)
}
