use serde::Deserialize;

/// Where a project's tasks are written down for people to see. The office keeps its own list either way.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(tag = "platform", rename_all = "lowercase", deny_unknown_fields)]
pub enum TaskPlatformConfig {
    /// Issues of the project's repository.
    Github,
    Clickup {
        list: String,
        /// The environment variable that holds the token.
        #[serde(rename = "token-variable", default = "default_token_variable")]
        token_variable: String,
        /// The list's status of a finished task.
        #[serde(rename = "done-status", default = "default_done_status")]
        done_status: String,
    },
}

fn default_token_variable() -> String {
    "CLICKUP_TOKEN".to_owned()
}

fn default_done_status() -> String {
    "complete".to_owned()
}
