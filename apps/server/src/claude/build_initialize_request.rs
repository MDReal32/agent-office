use serde_json::{Value, json};

use super::claude_session_options::ClaudeSessionOptions;

/// The first control request of a session: what the Agent SDK hands Claude Code there rather than on
/// the command line.
pub fn build_initialize_request(options: &ClaudeSessionOptions) -> Value {
    json!({
        "subtype": "initialize",
        "appendSystemPrompt": options.append_system_prompt,
        "agentProgressSummaries": options.agent_progress_summaries,
    })
}
