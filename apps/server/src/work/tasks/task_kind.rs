use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum TaskKind {
    /// Plans the feature, after writing the project's first brain when it has none.
    Plan,
    Build,
    Test,
}

impl TaskKind {
    /// Whether people see it in the project's task platform.
    pub fn is_shown(self) -> bool {
        self != Self::Plan
    }
}
