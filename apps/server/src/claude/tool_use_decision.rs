use serde::Serialize;

/// The answer to a `ToolUseRequest`, as Claude Code reads it.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "behavior", rename_all = "lowercase")]
pub enum ToolUseDecision {
    Allow {
        #[serde(rename = "updatedInput")]
        updated_input: serde_json::Value,
    },
    Deny {
        message: String,
    },
}
