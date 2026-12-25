use serde::Deserialize;

use super::agent_tools::AgentTools;
use crate::claude::effort_level::EffortLevel;
use crate::floor_plan::person::Person;

/// What the page edits of an agent file's frontmatter.
#[derive(Debug, Clone, Deserialize)]
pub struct AgentFileFrontmatter {
    pub name: Option<String>,
    pub description: Option<String>,
    pub department: Option<String>,
    pub model: Option<String>,
    #[serde(rename = "backup-model")]
    pub backup_model: Option<String>,
    pub effort: Option<EffortLevel>,
    pub tools: Option<AgentTools>,
    pub person: Option<Person>,
}
