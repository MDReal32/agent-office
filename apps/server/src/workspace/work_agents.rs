use serde::Deserialize;

/// The workspace's agents that do each part of the work, by name. A part without one is done from the
/// office's own instructions alone.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(default, deny_unknown_fields, rename_all = "kebab-case")]
pub struct WorkAgents {
    pub planner: Option<String>,
    pub builder: Option<String>,
    pub reviewer: Option<String>,
    pub tester: Option<String>,
}
