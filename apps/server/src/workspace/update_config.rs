use serde::Deserialize;

/// How the office gets its own newest version: from one of the projects it works on, which is the
/// office itself. What it builds runs as the office, so only the owner's own `office.yml` says this.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
pub struct UpdateConfig {
    pub project: String,
    /// The command that builds it, run in a clone of the project.
    pub build: String,
    /// The program the build makes, relative to the clone.
    pub executable: String,
}
