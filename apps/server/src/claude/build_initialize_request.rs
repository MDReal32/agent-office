use serde_json::{Map, Value, json};

use super::claude_session_options::ClaudeSessionOptions;

/// The first control request of a session: what the Agent SDK hands Claude Code there rather than on
/// the command line.
pub fn build_initialize_request(options: &ClaudeSessionOptions) -> Value {
    let mut request = Map::from_iter([
        ("subtype".to_owned(), json!("initialize")),
        (
            "agentProgressSummaries".to_owned(),
            json!(options.agent_progress_summaries),
        ),
    ]);
    if let Some(system_prompt) = &options.system_prompt {
        request.insert("systemPrompt".to_owned(), json!([system_prompt]));
    }
    if !options.append_system_prompt.is_empty() {
        request.insert("appendSystemPrompt".to_owned(), json!(options.append_system_prompt));
    }
    if !options.mcp_servers.is_empty() {
        request.insert("sdkMcpServers".to_owned(), json!(options.mcp_servers));
    }
    if let Some(output_schema) = &options.output_schema {
        request.insert("jsonSchema".to_owned(), output_schema.clone());
    }

    Value::Object(request)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::build_initialize_request;
    use crate::claude::claude_session_options::ClaudeSessionOptions;

    #[test]
    fn hands_over_an_office_session_its_instructions_and_servers() {
        let options = ClaudeSessionOptions {
            append_system_prompt: "Be brief.".to_owned(),
            mcp_servers: vec!["office".to_owned()],
            agent_progress_summaries: true,
            ..ClaudeSessionOptions::default()
        };

        assert_eq!(
            build_initialize_request(&options),
            json!({
                "subtype": "initialize",
                "agentProgressSummaries": true,
                "appendSystemPrompt": "Be brief.",
                "sdkMcpServers": ["office"],
            })
        );
    }

    #[test]
    fn hands_over_a_one_off_session_its_own_system_prompt_and_answer_schema() {
        let options = ClaudeSessionOptions {
            system_prompt: Some("You draft.".to_owned()),
            output_schema: Some(json!({ "type": "object" })),
            ..ClaudeSessionOptions::default()
        };

        assert_eq!(
            build_initialize_request(&options),
            json!({
                "subtype": "initialize",
                "agentProgressSummaries": false,
                "systemPrompt": ["You draft."],
                "jsonSchema": { "type": "object" },
            })
        );
    }
}
