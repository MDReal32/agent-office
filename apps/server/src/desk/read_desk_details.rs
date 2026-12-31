use super::constants::{COORDINATOR_ABOUT, MASTER_ABOUT, PART_DESKS, REPOSITORY_COORDINATOR_ABOUT};
use super::describe_coordinator::describe_coordinator;
use super::desk_details::DeskDetails;
use super::list_coordinated_features::list_coordinated_features;
use crate::app::office_state::OfficeState;
use crate::exceptions::http_exception::HttpException;
use crate::exceptions::internal_server_error::internal_server_error;
use crate::floor_plan::occupant::Occupant;
use crate::roster::list_readable_agents::list_readable_agents;
use crate::workspace::repository_id::repository_id;

/// Tells of whoever sits at a desk. An unknown one, such as a founder's or a session's, says only since when
/// it is as it is.
pub fn read_desk_details(state: &OfficeState, desk: &Occupant) -> Result<DeskDetails, HttpException> {
    let details = if desk.id == state.floor_plan.current().coordinator || desk.coordination.is_some() {
        read_coordinator(state, desk)?
    } else {
        read_agent(state, desk)?
    };

    Ok(DeskDetails {
        since: state
            .events
            .work()
            .changed_at(&desk.id)
            .map(|moment| moment.to_string()),
        running_model: state.events.work().model_of(&desk.id),
        ..details
    })
}

fn read_coordinator(state: &OfficeState, desk: &Occupant) -> Result<DeskDetails, HttpException> {
    let coordination = desk.coordination.as_ref();
    let is_the_offices = desk.id == state.floor_plan.current().coordinator;
    let repository = coordination
        .and_then(|coordination| coordination.repository.as_deref())
        .filter(|_| !is_the_offices);
    let projects = state.work.tools.projects();
    let office = repository.and_then(|name| projects.offices.values().find(|office| office.name == name));
    let details = match office {
        Some(office) => describe_coordinator(&office.root, &office.config, REPOSITORY_COORDINATOR_ABOUT),
        None => {
            let is_master = coordination.is_some_and(|coordination| coordination.is_master);
            let about = if is_master { MASTER_ABOUT } else { COORDINATOR_ABOUT };
            describe_coordinator(&state.workspace_root, &state.config, about)
        }
    };
    let features = list_coordinated_features(&state.work.tools, repository).map_err(internal_server_error)?;

    Ok(DeskDetails {
        features: (!projects.configs.is_empty()).then_some(features),
        ..details
    })
}

fn read_agent(state: &OfficeState, desk: &Occupant) -> Result<DeskDetails, HttpException> {
    let projects = state.work.tools.projects();
    let office = desk
        .repository
        .as_ref()
        .and_then(|name| projects.offices.values().find(|office| &office.name == name));
    let agents = match office {
        Some(office) => list_readable_agents(&office.agents_directory()),
        None => state.agent_files.list()?,
    };
    let own_id = office.map_or(desk.id.as_str(), |office| {
        desk.id
            .strip_prefix(&repository_id(&office.name, ""))
            .unwrap_or(&desk.id)
    });
    if let Some(agent) = agents.into_iter().find(|agent| agent.id == own_id) {
        return Ok(agent.into());
    }

    Ok(PART_DESKS
        .iter()
        .find(|(id, _)| *id == desk.id)
        .map(|(_, about)| DeskDetails {
            about: Some((*about).to_owned()),
            model: Some(state.config.work.model.clone()),
            backup_model: state.config.work.backup_model.clone(),
            effort: Some(state.config.work.effort),
            ..DeskDetails::default()
        })
        .unwrap_or_default())
}
