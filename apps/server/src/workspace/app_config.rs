use serde::Deserialize;

/// How the tester starts the project's app on this machine, in words or commands, and where it opens.
/// `{port}` stands for a port that only the agent at work has.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AppConfig {
    pub start: String,
    pub url: Option<String>,
}
