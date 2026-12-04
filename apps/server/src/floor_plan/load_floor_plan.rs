use std::path::Path;

use super::build_floor_plan::build_floor_plan;
use super::floor_plan::FloorPlan;
use super::floor_plan_error::FloorPlanError;
use super::floor_plan_layout::FloorPlanLayout;
use super::read_person::read_person;
use super::read_workspace_agents::read_workspace_agents;
use super::workspace_agent::WorkspaceAgent;
use crate::workspace::load_office_config::load_office_config;

/// The floor plan as the workspace describes it on disk now, in its `office.yml` and its agent files,
/// so a change to either shows without restarting the office.
// TODO: seat the agents still waiting for their hiring pull request, once hiring is ported.
pub fn load_floor_plan(workspace_root: &Path) -> Result<FloorPlan, FloorPlanError> {
    let config = load_office_config(workspace_root)?;
    let agents = read_workspace_agents(&workspace_root.join(&config.agents))?;
    let read_person_at = |person: Option<&String>| {
        person
            .map(|path| read_person(&workspace_root.join(path)))
            .transpose()
            .map(Option::flatten)
    };
    let coordinator = WorkspaceAgent {
        id: config.coordinator.agent.clone(),
        department: config.coordinator.department.clone(),
        person: read_person_at(config.coordinator.person.as_ref())?,
    };
    let assistant = read_person_at(config.assistant.person.as_ref())?;

    Ok(build_floor_plan(
        &FloorPlanLayout { rooms: config.rooms },
        coordinator,
        agents,
        assistant,
    ))
}
