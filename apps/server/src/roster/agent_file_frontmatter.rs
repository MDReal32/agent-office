use serde::Deserialize;

use super::agent_tools::AgentTools;
use crate::floor_plan::person::Person;

/// What the page edits of an agent file's frontmatter.
#[derive(Debug, Clone, Deserialize)]
pub struct AgentFileFrontmatter {
    pub name: Option<String>,
    pub description: Option<String>,
    pub department: Option<String>,
    pub model: Option<String>,
    pub tools: Option<AgentTools>,
    pub person: Option<Person>,
}
