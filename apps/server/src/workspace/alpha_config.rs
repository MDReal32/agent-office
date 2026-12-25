use serde::Deserialize;

/// How the project's alpha is built and reached: the office pushes the commit that passed the local
/// test to `branch`, or leaves it on the integration branch without one, and the project's own CI does
/// the rest.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
pub struct AlphaConfig {
    pub branch: Option<String>,
    pub url: String,
    /// A page that holds the commit alpha runs, which the office waits for.
    pub version_url: Option<String>,
    #[serde(default = "default_wait_minutes")]
    pub wait_minutes: u64,
}

fn default_wait_minutes() -> u64 {
    20
}
