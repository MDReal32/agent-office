use serde::Deserialize;

/// The agent the founders talk to, which hands work to the others.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CoordinatorConfig {
    pub agent: String,
    pub department: Option<String>,
    pub model: Option<String>,
    pub person: Option<String>,
    pub instructions: Option<String>,
}
