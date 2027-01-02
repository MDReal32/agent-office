use serde::Deserialize;

use super::person::Person;

/// What the office reads of an agent file's frontmatter, beside what Claude Code reads there.
#[derive(Debug, Clone, Deserialize)]
pub struct AgentFrontmatter {
    pub name: Option<String>,
    pub department: Option<String>,
    pub person: Option<Person>,
}
