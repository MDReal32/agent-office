use std::path::PathBuf;

use super::roster_agent::RosterAgent;

/// An agent with the file it is defined in, and that file's frontmatter as it is, so a change keeps
/// the settings the page doesn't edit.
#[derive(Debug, Clone, PartialEq)]
pub struct AgentFile {
    pub path: PathBuf,
    pub agent: RosterAgent,
    pub frontmatter: serde_norway::Mapping,
}
