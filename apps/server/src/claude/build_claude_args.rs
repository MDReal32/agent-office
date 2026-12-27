use serde_json::json;

use super::claude_session_options::ClaudeSessionOptions;
use super::constants::{PERMISSION_PROMPT_TOOL, STREAM_JSON};

/// Claude Code's command line for a session the office drives over stdin and stdout, in the order the
/// Agent SDK gives the same options. A session that reads no settings doesn't get the account's own
/// connectors either, which come with every session otherwise and cost far more than the prompt.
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
    if let Some(max_turns) = options.max_turns {
        push("--max-turns", max_turns.to_string());
    }
    if let Some(model) = &options.model {
        push("--model", model.clone());
    }
    if let Some(backup_model) = &options.backup_model {
        push("--fallback-model", backup_model.clone());
    }
    if let Some(effort) = options.effort {
        push("--effort", effort.as_str().to_owned());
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
    if let Some(tools) = &options.tools {
        push("--tools", tools.join(","));
    }
    push("--permission-mode", options.permission_mode.clone());
    if let Some(settings) = &options.settings {
        push("--settings", settings.to_string());
    }
    if !options.program_servers.is_empty() {
        push(
            "--mcp-config",
            json!({ "mcpServers": options.program_servers }).to_string(),
        );
    }
    args.push(format!("--setting-sources={}", options.setting_sources.join(",")));
    if options.is_one_off || options.setting_sources.is_empty() || !options.program_servers.is_empty() {
        args.push("--strict-mcp-config".to_owned());
    }
    if options.is_one_off {
        args.push("--no-session-persistence".to_owned());
    }
    if options.include_partial_messages {
        args.push("--include-partial-messages".to_owned());
    }

    args
}

#[cfg(test)]
mod tests {
    use indexmap::IndexMap;
    use serde_json::json;

    use super::build_claude_args;
    use crate::claude::claude_session_options::ClaudeSessionOptions;
    use crate::claude::effort_level::EffortLevel;
    use crate::claude::program_server::ProgramServer;

    #[test]
    fn runs_claude_code_over_stream_json_with_the_session_options() {
        let options = ClaudeSessionOptions {
            setting_sources: vec!["project".to_owned()],
            agent: Some("ba-assistant".to_owned()),
            backup_model: Some("opus".to_owned()),
            effort: Some(EffortLevel::Xhigh),
            allowed_tools: vec!["Grep".to_owned(), "Glob".to_owned()],
            append_system_prompt: "Be brief.".to_owned(),
            resume: Some("session-1".to_owned()),
            settings: Some(json!({ "env": { "A": "1" } })),
            include_partial_messages: true,
            ..ClaudeSessionOptions::default()
        };

        assert_eq!(
            build_claude_args(&options),
            [
                "--output-format",
                "stream-json",
                "--verbose",
                "--input-format",
                "stream-json",
                "--fallback-model",
                "opus",
                "--effort",
                "xhigh",
                "--agent",
                "ba-assistant",
                "--permission-prompt-tool",
                "stdio",
                "--resume",
                "session-1",
                "--allowedTools",
                "Grep,Glob",
                "--permission-mode",
                "default",
                "--settings",
                r#"{"env":{"A":"1"}}"#,
                "--setting-sources=project",
                "--include-partial-messages",
            ]
        );
    }

    #[test]
    fn runs_a_one_off_session_with_no_tools_no_settings_and_no_saved_session() {
        let options = ClaudeSessionOptions {
            model: Some("sonnet".to_owned()),
            tools: Some(vec![]),
            max_turns: Some(30),
            is_one_off: true,
            ..ClaudeSessionOptions::default()
        };

        assert_eq!(
            build_claude_args(&options)[5..],
            [
                "--max-turns",
                "30",
                "--model",
                "sonnet",
                "--permission-prompt-tool",
                "stdio",
                "--tools",
                "",
                "--permission-mode",
                "default",
                "--setting-sources=",
                "--strict-mcp-config",
                "--no-session-persistence",
            ]
        );
    }

    #[test]
    fn leaves_the_accounts_connectors_out_of_a_session_without_settings() {
        let args = build_claude_args(&ClaudeSessionOptions::default());

        assert!(args.contains(&"--strict-mcp-config".to_owned()));
    }

    #[test]
    fn starts_the_sessions_own_mcp_servers_and_no_others() {
        let options = ClaudeSessionOptions {
            program_servers: IndexMap::from([(
                "browser".to_owned(),
                ProgramServer {
                    command: "npx".to_owned(),
                    args: vec!["a-browser".to_owned()],
                },
            )]),
            ..ClaudeSessionOptions::default()
        };

        assert_eq!(
            build_claude_args(&options)[9..],
            [
                "--mcp-config",
                r#"{"mcpServers":{"browser":{"command":"npx","args":["a-browser"]}}}"#,
                "--setting-sources=",
                "--strict-mcp-config",
            ]
        );
    }
}
