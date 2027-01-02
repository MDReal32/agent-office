use serde::Deserialize;

/// Marks an `office.yml` as an office home's, which holds the repositories in folders of their own.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(default, deny_unknown_fields, rename_all = "kebab-case")]
pub struct MultirepoConfig {
    /// The repository that holds the agents, relative to the home. Every other path in the file is
    /// relative to it.
    pub main: Option<String>,
}
