use serde_norway::{Mapping, Value};

use super::agent_file_frontmatter::AgentFileFrontmatter;
use super::parse_tools::parse_tools;
use super::roster_agent::RosterAgent;
use crate::floor_plan::checked_person::checked_person;
use crate::floor_plan::checked_text::checked_text;
use crate::floor_plan::split_frontmatter::split_frontmatter;

/// The agent an agent file's text describes, named by the `name` it gives Claude Code or else
/// `file_name`, and its frontmatter as it is, or why the text describes none.
pub fn parse_agent_markdown(markdown: &str, file_name: &str) -> Result<(RosterAgent, Mapping), String> {
    let split = split_frontmatter(markdown)?;
    let frontmatter = match split.frontmatter {
        Some(Value::Mapping(mapping)) => mapping,
        _ => Mapping::new(),
    };
    let read: AgentFileFrontmatter =
        serde_norway::from_value(Value::Mapping(frontmatter.clone())).map_err(|error| error.to_string())?;
    let trimmed = |field: &str, text: Option<String>| text.map(|text| checked_text(field, text)).transpose();
    let agent = RosterAgent {
        id: trimmed("name", read.name)?.unwrap_or_else(|| file_name.to_owned()),
        description: read.description.unwrap_or_default(),
        department: trimmed("department", read.department)?,
        model: trimmed("model", read.model)?,
        backup_model: trimmed("backup-model", read.backup_model)?,
        effort: read.effort,
        tools: parse_tools(read.tools),
        person: read.person.map(checked_person).transpose()?,
        instructions: split.body.trim_start().to_owned(),
    };

    Ok((agent, frontmatter))
}
