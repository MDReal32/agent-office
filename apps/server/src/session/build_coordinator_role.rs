use std::path::Path;

use super::constants::{COORDINATOR_INSTRUCTIONS, COORDINATOR_PERSONALITY};
use super::session_error::SessionError;
use super::session_role::SessionRole;
use crate::workspace::coordinator_config::CoordinatorConfig;

/// The coordinator runs as Claude Code's own main thread, told the office's instructions and then
/// the workspace's own, from the file `office.yml` names.
pub fn build_coordinator_role(
    workspace_root: &Path,
    coordinator: &CoordinatorConfig,
) -> Result<SessionRole, SessionError> {
    let workspace_instructions = match &coordinator.instructions {
        Some(file) => {
            let path = workspace_root.join(file);
            std::fs::read_to_string(&path)
                .map_err(|source| SessionError::CoordinatorInstructions { path, source })?
                .trim()
                .to_owned()
        }
        None => String::new(),
    };
    let instructions = [
        COORDINATOR_INSTRUCTIONS,
        COORDINATOR_PERSONALITY,
        workspace_instructions.as_str(),
    ]
    .into_iter()
    .filter(|text| !text.is_empty())
    .collect::<Vec<_>>()
    .join("\n\n");

    Ok(SessionRole {
        agent: None,
        model: coordinator.model.clone(),
        backup_model: coordinator.backup_model.clone(),
        effort: coordinator.effort,
        instructions,
        settings: None,
    })
}
