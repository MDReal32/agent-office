use super::claude_session_options::ClaudeSessionOptions;
use super::constants::{PERMISSION_PROMPT_TOOL, STREAM_JSON};

/// Claude Code's command line for a session the office drives over stdin and stdout, in the order the
/// Agent SDK gives the same options.
pub fn build_claude_args(options: &ClaudeSessionOptions) -> Vec<String> {
    let mut args: Vec<String> = [
        "--output-format",
        STREAM_JSON,
        "--verbose",
        "--input-format",
        STREAM_JSON,
    ]
    .map(str::to_owned)
    .to_vec();
    let mut push = |flag: &str, value: String| {
        args.push(flag.to_owned());
        args.push(value);
    };
    if let Some(model) = &options.model {
        push("--model", model.clone());
    }
    if let Some(agent) = &options.agent {
        push("--agent", agent.clone());
    }
    push("--permission-prompt-tool", PERMISSION_PROMPT_TOOL.to_owned());
    if let Some(resume) = &options.resume {
        push("--resume", resume.clone());
    }
    if !options.allowed_tools.is_empty() {
        push("--allowedTools", options.allowed_tools.join(","));
    }
    push("--setting-sources", options.setting_sources.join(","));
    push("--permission-mode", options.permission_mode.clone());
    if let Some(settings) = &options.settings {
        push("--settings", settings.to_string());
    }
    if options.include_partial_messages {
        args.push("--include-partial-messages".to_owned());
    }

    args
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;
    use std::path::PathBuf;

    use serde_json::json;

    use super::build_claude_args;
    use crate::claude::claude_session_options::ClaudeSessionOptions;

    #[test]
    fn runs_claude_code_over_stream_json_with_the_session_options() {
        let options = ClaudeSessionOptions {
            cwd: PathBuf::from("/workspace"),
            environment: HashMap::new(),
            setting_sources: vec!["project".to_owned()],
            permission_mode: "default".to_owned(),
            agent: Some("ba-assistant".to_owned()),
            model: None,
            allowed_tools: vec!["Grep".to_owned(), "Glob".to_owned()],
            append_system_prompt: "Be brief.".to_owned(),
            resume: Some("session-1".to_owned()),
            settings: Some(json!({ "env": { "A": "1" } })),
            include_partial_messages: true,
            agent_progress_summaries: true,
        };

        assert_eq!(
            build_claude_args(&options),
            [
                "--output-format",
                "stream-json",
                "--verbose",
                "--input-format",
                "stream-json",
                "--agent",
                "ba-assistant",
                "--permission-prompt-tool",
                "stdio",
                "--resume",
                "session-1",
                "--allowedTools",
                "Grep,Glob",
                "--setting-sources",
                "project",
                "--permission-mode",
                "default",
                "--settings",
                r#"{"env":{"A":"1"}}"#,
                "--include-partial-messages",
            ]
        );
    }
}
