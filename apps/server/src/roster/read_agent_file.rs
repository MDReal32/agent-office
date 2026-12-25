use std::path::Path;

use super::agent_file::AgentFile;
use super::parse_agent_markdown::parse_agent_markdown;
use crate::floor_plan::floor_plan_error::FloorPlanError;

/// An agent file as the page edits it, named by the `name` it gives Claude Code or else by its file.
pub fn read_agent_file(path: &Path) -> Result<AgentFile, FloorPlanError> {
    let markdown = std::fs::read_to_string(path).map_err(|source| FloorPlanError::Read {
        path: path.to_path_buf(),
        source,
    })?;
    let file_name = path
        .file_stem()
        .map(|stem| stem.to_string_lossy().into_owned())
        .unwrap_or_default();
    let (agent, frontmatter) =
        parse_agent_markdown(&markdown, &file_name).map_err(|reason| FloorPlanError::AgentFileInvalid {
            path: path.to_path_buf(),
            reason,
        })?;

    Ok(AgentFile {
        path: path.to_path_buf(),
        agent,
        frontmatter,
    })
}
