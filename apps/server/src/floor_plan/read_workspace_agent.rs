use std::path::Path;

use super::agent_frontmatter::AgentFrontmatter;
use super::checked_person::checked_person;
use super::checked_text::checked_text;
use super::floor_plan_error::FloorPlanError;
use super::read_frontmatter::read_frontmatter;
use super::workspace_agent::WorkspaceAgent;

/// An agent is known by the `name` its file gives Claude Code, and by the file's name when it gives
/// none.
pub fn read_workspace_agent(path: &Path) -> Result<WorkspaceAgent, FloorPlanError> {
    let markdown = std::fs::read_to_string(path).map_err(|source| FloorPlanError::Read {
        path: path.to_path_buf(),
        source,
    })?;
    let invalid = |reason: String| FloorPlanError::AgentFileInvalid {
        path: path.to_path_buf(),
        reason,
    };
    let frontmatter: AgentFrontmatter = serde_norway::from_value(read_frontmatter(&markdown).map_err(invalid)?)
        .map_err(|error| invalid(error.to_string()))?;
    let file_name = path
        .file_stem()
        .map(|stem| stem.to_string_lossy().into_owned())
        .unwrap_or_default();

    Ok(WorkspaceAgent {
        id: frontmatter
            .name
            .map(|name| checked_text("name", name))
            .transpose()
            .map_err(invalid)?
            .unwrap_or(file_name),
        department: frontmatter
            .department
            .map(|department| checked_text("department", department))
            .transpose()
            .map_err(invalid)?,
        person: frontmatter.person.map(checked_person).transpose().map_err(invalid)?,
    })
}
