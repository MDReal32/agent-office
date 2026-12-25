use std::path::Path;

use super::agent_file::AgentFile;
use super::agent_file_frontmatter::AgentFileFrontmatter;
use super::parse_tools::parse_tools;
use super::roster_agent::RosterAgent;
use crate::floor_plan::checked_person::checked_person;
use crate::floor_plan::checked_text::checked_text;
use crate::floor_plan::floor_plan_error::FloorPlanError;
use crate::floor_plan::split_frontmatter::split_frontmatter;

/// An agent file as the page edits it, named by the `name` it gives Claude Code or else by its file.
pub fn read_agent_file(path: &Path) -> Result<AgentFile, FloorPlanError> {
    let markdown = std::fs::read_to_string(path).map_err(|source| FloorPlanError::Read {
        path: path.to_path_buf(),
        source,
    })?;
    let invalid = |reason: String| FloorPlanError::AgentFileInvalid {
        path: path.to_path_buf(),
        reason,
    };
    let split = split_frontmatter(&markdown).map_err(invalid)?;
    let frontmatter = match split.frontmatter {
        Some(serde_norway::Value::Mapping(mapping)) => mapping,
        _ => serde_norway::Mapping::new(),
    };
    let read: AgentFileFrontmatter = serde_norway::from_value(serde_norway::Value::Mapping(frontmatter.clone()))
        .map_err(|error| invalid(error.to_string()))?;
    let trimmed =
        |field: &str, text: Option<String>| text.map(|text| checked_text(field, text)).transpose().map_err(invalid);
    let file_name = path
        .file_stem()
        .map(|stem| stem.to_string_lossy().into_owned())
        .unwrap_or_default();

    Ok(AgentFile {
        path: path.to_path_buf(),
        agent: RosterAgent {
            id: trimmed("name", read.name)?.unwrap_or(file_name),
            description: read.description.unwrap_or_default(),
            department: trimmed("department", read.department)?,
            model: trimmed("model", read.model)?,
            backup_model: trimmed("backup-model", read.backup_model)?,
            effort: read.effort,
            tools: parse_tools(read.tools),
            person: read.person.map(checked_person).transpose().map_err(invalid)?,
            instructions: split.body.trim_start().to_owned(),
        },
        frontmatter,
    })
}
