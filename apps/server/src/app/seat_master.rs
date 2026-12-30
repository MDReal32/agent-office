use std::path::Path;
use std::sync::Arc;

use crate::session::build_coordinator_role::build_coordinator_role;
use crate::session::build_home_access::build_home_access;
use crate::session::constants::REPOSITORY_OFFICE_INSTRUCTIONS;
use crate::session::describe_only_repository::describe_only_repository;
use crate::session::lead_seat::LeadSeat;
use crate::session::session_error::SessionError;
use crate::work::coordinator::build_work_instructions::build_work_instructions;
use crate::work::coordinator::describe_home::describe_home;
use crate::workspace::home_offices::HomeOffices;
use crate::workspace::office_config::OfficeConfig;

/// Where the coordinator who talks with the owner works, and as what: in a home's only repository as its
/// coordinator too, and in the home as the master of several. `name` is who the owner knows them as.
pub fn seat_master(
    home: &HomeOffices,
    config: &OfficeConfig,
    office_root: &Path,
    workspace_root: &Path,
    name: Option<&str>,
) -> Result<LeadSeat, SessionError> {
    let only_office = home.only_office();
    let (root, mut role) = match only_office {
        Some(office) => (
            office.root.as_path(),
            build_coordinator_role(&office.root, &office.config)?,
        ),
        None => (workspace_root, build_coordinator_role(workspace_root, config)?),
    };
    role.settings = config.is_of_home().then(|| build_home_access(office_root));
    let mut instructions = vec![role.instructions];
    if only_office.is_some() {
        instructions.push(describe_only_repository(office_root, name));
    }
    if !config.is_of_home() {
        instructions.push(REPOSITORY_OFFICE_INSTRUCTIONS.to_owned());
    }
    if !config.work.projects.is_empty() {
        instructions.push(build_work_instructions(&config.work.projects));
        if home.has_master(config) {
            instructions.push(describe_home(home));
        }
    }
    role.instructions = instructions.join("\n\n");

    Ok(LeadSeat::new(Arc::new(root.to_path_buf()), role))
}
