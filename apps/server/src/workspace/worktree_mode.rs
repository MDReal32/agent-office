use serde::Deserialize;

/// Whether every task of a project gets a folder of its own to work in.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum WorktreeMode {
    /// The project has one folder, and only a task that starts while it is taken gets another.
    #[default]
    Auto,
    On,
    /// Everything is done in the one folder, one agent after the other.
    Off,
}
