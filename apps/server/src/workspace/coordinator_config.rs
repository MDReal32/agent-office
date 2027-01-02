use serde::Deserialize;

use crate::claude::effort_level::EffortLevel;

/// The agent the founders talk to, which hands work to the others.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub struct CoordinatorConfig {
    pub agent: String,
    pub department: Option<String>,
    pub model: Option<String>,
    pub backup_model: Option<String>,
    pub effort: Option<EffortLevel>,
    pub person: Option<String>,
    pub instructions: Option<String>,
}
