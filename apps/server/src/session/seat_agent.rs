use std::path::Path;
use std::sync::Arc;

use serde_json::json;

use super::build_agent_role::build_agent_role;
use super::deny_reading::deny_reading;
use super::lead_seat::LeadSeat;
use super::list_closed_places::list_closed_places;
use super::session_error::SessionError;
use super::session_tools::SessionTools;
use crate::workspace::constants::REPOSITORIES_DIRECTORY;
use crate::workspace::read_repository_office::read_repository_office;
use crate::workspace::repository_id::repository_id;
use crate::workspace::work_config::WorkConfig;

/// Where an agent a founder writes to works, and as whom. An agent of a home's repository works in that
/// repository, under the name its file has there, and may not read the others.
pub fn seat_agent(tools: &SessionTools, desk_id: &str) -> Result<LeadSeat, SessionError> {
    let Some(repository) = tools.floor_plan.repository_of(desk_id) else {
        let role = build_agent_role(desk_id, tools.writers.get(desk_id));
        return Ok(LeadSeat::new(tools.workspace_root.clone(), role));
    };
    let home: &Path = &tools.office_root;
    let root = home.join(REPOSITORIES_DIRECTORY).join(&repository);
    let office = read_repository_office(&repository, &root, String::new(), &WorkConfig::default())?;
    let agent_id = desk_id.strip_prefix(&repository_id(&repository, "")).unwrap_or(desk_id);
    let mut role = build_agent_role(agent_id, None);
    if let Some(settings) = &mut role.settings {
        settings["permissions"] = json!({ "deny": deny_reading(&list_closed_places(home, &repository)) });
    }

    Ok(LeadSeat {
        agents_directory: Some(office.agents_directory()),
        ..LeadSeat::new(Arc::new(root), role)
    })
}
