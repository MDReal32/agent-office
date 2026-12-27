use std::path::Path;

use super::own_coordinator::OwnCoordinator;
use super::session_error::SessionError;
use crate::roster::read_agent_file::read_agent_file;
use crate::workspace::office_config::OfficeConfig;

/// What a workspace says of its coordinator: in the file `office.yml` names, or else in the
/// coordinator's agent file. What `office.yml` says of its model and effort goes before what that file
/// says.
pub fn read_own_coordinator(workspace_root: &Path, config: &OfficeConfig) -> Result<OwnCoordinator, SessionError> {
    let coordinator = &config.coordinator;
    let agent_file = workspace_root
        .join(&config.agents)
        .join(format!("{}.md", coordinator.agent));
    let agent = agent_file
        .is_file()
        .then(|| read_agent_file(&agent_file))
        .transpose()?
        .map(|file| file.agent);
    let instructions = match &coordinator.instructions {
        Some(file) => {
            let path = workspace_root.join(file);
            std::fs::read_to_string(&path).map_err(|source| SessionError::CoordinatorInstructions { path, source })?
        }
        None => agent
            .as_ref()
            .map(|agent| agent.instructions.clone())
            .unwrap_or_default(),
    };
    let of_agent = agent.as_ref();

    Ok(OwnCoordinator {
        model: coordinator
            .model
            .clone()
            .or_else(|| of_agent.and_then(|agent| agent.model.clone())),
        backup_model: coordinator
            .backup_model
            .clone()
            .or_else(|| of_agent.and_then(|agent| agent.backup_model.clone())),
        effort: coordinator.effort.or_else(|| of_agent.and_then(|agent| agent.effort)),
        instructions: Some(instructions.trim().to_owned()).filter(|text| !text.is_empty()),
    })
}
