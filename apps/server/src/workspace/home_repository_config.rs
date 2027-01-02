use serde::Deserialize;

/// A repository of an office home, in `repos/` under its name. How it works is in an `office.yml` of
/// its own.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HomeRepositoryConfig {
    /// Whose it is on GitHub and what it is called there, as `owner/name`.
    pub github: String,
}
