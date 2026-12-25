use serde::Deserialize;

/// How the tester starts the project's app on this machine, in words or commands, and where it opens.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AppConfig {
    pub start: String,
    pub url: Option<String>,
}
