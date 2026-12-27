use std::path::PathBuf;
use std::sync::Arc;

use futures_util::future::BoxFuture;

use super::constants::{FILE_PATH_INPUT, NOTEBOOK_PATH_INPUT, NOTEBOOK_TOOL, SHELL_TOOL, WRITER_FILE_TOOLS};
use super::is_writer_command_allowed::is_writer_command_allowed;
use super::is_writer_file_allowed::is_writer_file_allowed;
use crate::claude::claude_host::ClaudeHost;
use crate::claude::tool_use_decision::ToolUseDecision;
use crate::claude::tool_use_request::ToolUseRequest;
use crate::session::tool_denial::ToolDenial;
use crate::workspace::writer_config::WriterConfig;

/// Lets a writer change the files inside its paths and run its programs and commands, and leaves every
/// other tool call that needs a person's OK to the denial every session has.
pub struct WriterApproval {
    pub workspace_root: Arc<PathBuf>,
    pub writer: WriterConfig,
    pub denial: ToolDenial,
}

impl WriterApproval {
    fn is_allowed(&self, request: &ToolUseRequest) -> bool {
        let text = |name: &str| request.input.get(name).and_then(serde_json::Value::as_str);
        let is_file_allowed = |name: &str| {
            text(name).is_some_and(|path| is_writer_file_allowed(&self.workspace_root, &self.writer.paths, path))
        };
        match request.tool_name.as_str() {
            SHELL_TOOL => text("command").is_some_and(|command| is_writer_command_allowed(&self.writer, command)),
            NOTEBOOK_TOOL => is_file_allowed(NOTEBOOK_PATH_INPUT),
            tool if WRITER_FILE_TOOLS.contains(&tool) => is_file_allowed(FILE_PATH_INPUT),
            _ => false,
        }
    }
}

impl ClaudeHost for WriterApproval {
    fn decide_tool_use(&self, request: ToolUseRequest) -> BoxFuture<'static, ToolUseDecision> {
        if !self.is_allowed(&request) {
            return self.denial.decide_tool_use(request);
        }

        Box::pin(async move {
            ToolUseDecision::Allow {
                updated_input: request.input,
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use std::sync::Arc;

    use serde_json::{Value, json};

    use super::WriterApproval;
    use crate::claude::claude_host::ClaudeHost;
    use crate::claude::tool_use_decision::ToolUseDecision;
    use crate::claude::tool_use_request::ToolUseRequest;
    use crate::events::office_event_bus::OfficeEventBus;
    use crate::session::task_registry::TaskRegistry;
    use crate::session::tool_denial::ToolDenial;
    use crate::workspace::writer_config::WriterConfig;

    struct Asked {
        decision: ToolUseDecision,
        denials: usize,
    }

    async fn ask(tool_name: &str, input: Value) -> Asked {
        let events = Arc::new(OfficeEventBus::default());
        let approval = WriterApproval {
            workspace_root: Arc::new(PathBuf::from("/workspace")),
            writer: WriterConfig {
                paths: vec!["docs/departments".to_owned(), ".claude/agents".to_owned()],
                programs: vec!["git".to_owned(), "gh".to_owned()],
                commands: vec!["yarn nx run docs:check".to_owned()],
                clean_checkout: true,
            },
            denial: ToolDenial {
                events: events.clone(),
                tasks: Arc::new(TaskRegistry::default()),
                lead_id: "hr-policy".to_owned(),
            },
        };
        let decision = approval
            .decide_tool_use(ToolUseRequest {
                tool_name: tool_name.to_owned(),
                input,
                agent_id: None,
                decision_reason: None,
            })
            .await;

        Asked {
            decision,
            denials: events.subscribe().replay.len(),
        }
    }

    async fn assert_allowed(tool_name: &str, input: Value) {
        let asked = ask(tool_name, input.clone()).await;

        assert_eq!(asked.decision, ToolUseDecision::Allow { updated_input: input });
        assert_eq!(asked.denials, 0);
    }

    async fn assert_denied(tool_name: &str, input: Value) {
        let asked = ask(tool_name, input.clone()).await;

        assert!(
            matches!(asked.decision, ToolUseDecision::Deny { .. }),
            "{tool_name} {input}"
        );
        assert_eq!(asked.denials, 1);
    }

    #[tokio::test]
    async fn lets_the_writer_change_a_file_inside_its_paths() {
        let path = "/workspace/docs/departments/hr/RULES.md";
        for tool in ["Edit", "Write", "MultiEdit"] {
            assert_allowed(tool, json!({ "file_path": path })).await;
        }
        assert_allowed("NotebookEdit", json!({ "notebook_path": path })).await;
    }

    #[tokio::test]
    async fn denies_a_write_outside_its_paths_or_without_a_path() {
        for input in [
            json!({ "file_path": "/workspace/apps/server/office/src/main.ts" }),
            json!({ "file_path": "docs/departments/../../../etc/passwd" }),
            json!({ "file_path": 7 }),
            json!({}),
        ] {
            assert_denied("Write", input).await;
        }
        let elsewhere = json!({
            "file_path": "/workspace/docs/departments/a.ipynb",
            "notebook_path": "/etc/a.ipynb"
        });
        assert_denied("NotebookEdit", elsewhere).await;
    }

    #[tokio::test]
    async fn lets_the_writer_run_its_programs_and_commands_and_nothing_else() {
        assert_allowed("Bash", json!({ "command": "git add -A && git commit -m 'docs: x'" })).await;
        for command in [
            "rm -rf docs",
            "git status && rm file",
            "echo $(git status)",
            "git status > out",
        ] {
            assert_denied("Bash", json!({ "command": command })).await;
        }
        assert_denied("Bash", json!({})).await;
    }

    #[tokio::test]
    async fn denies_every_other_tool() {
        assert_denied("WebFetch", json!({ "url": "https://example.com" })).await;
    }
}
