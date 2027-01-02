use std::fmt;
use std::path::PathBuf;
use std::sync::Arc;

use agent_office::claude::claude_host::ClaudeHost;
use agent_office::claude::claude_session_options::ClaudeSessionOptions;
use agent_office::claude::tool_use_decision::ToolUseDecision;
use agent_office::claude::tool_use_request::ToolUseRequest;
use agent_office::work::steps::constants::SAVE_PROMPT;
use serde_json::{Value, json};

/// One thing an agent was told, with the folder it works in and the host that decides on its tools.
#[derive(Clone)]
pub struct ScriptedTurn {
    pub prompt: String,
    pub folder: PathBuf,
    /// Which task's step the folder holds, such as `2-build`, also when it is the shared one.
    pub place: String,
    pub options: ClaudeSessionOptions,
    pub host: Arc<dyn ClaudeHost>,
    pub session_id: String,
}

impl ScriptedTurn {
    /// Which step the agent is in, by its folder and the report it is asked for.
    pub fn step(&self) -> &'static str {
        if self.prompt == SAVE_PROMPT {
            return "save";
        }
        let schema = self.options.output_schema.as_ref().map(Value::to_string);
        if schema.as_ref().is_some_and(|schema| schema.contains("is_answer")) {
            return "reply";
        }
        if schema.as_ref().is_some_and(|schema| schema.contains("is_new_version")) {
            return "idea";
        }
        if schema.as_ref().is_some_and(|schema| schema.contains("why_it_failed")) {
            return "summary";
        }
        if schema.as_ref().is_some_and(|schema| schema.contains("\"scoped\""))
            && self.place.rsplit('-').next() != Some("plan")
        {
            return "prepare";
        }
        match self.place.rsplit('-').next() {
            Some("plan") if schema.is_some_and(|schema| schema.contains("never_do_this")) => "learn",
            Some("plan") => "plan",
            Some("build") => "build",
            Some("review") => "review",
            Some("test") => "test",
            _ => "other",
        }
    }

    /// Whether the agent works in a copy of this project.
    pub fn is_in(&self, project: &str) -> bool {
        self.folder.iter().any(|part| part == project)
    }

    pub fn write(&self, path: &str, content: &str) {
        let file = self.folder.join(path);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, content).unwrap();
    }

    /// Whether it is the coordinator who was told this.
    pub fn is_for_the_coordinator(&self) -> bool {
        self.options.mcp_servers.iter().any(|name| name == "work")
    }

    /// What one of the coordinator's `work` tools answers.
    pub async fn use_work_tool(&self, name: &str, arguments: Value) -> String {
        self.use_tool("work", name, arguments).await
    }

    /// What one of the `thread` tools of a step answers.
    pub async fn use_thread_tool(&self, name: &str, arguments: Value) -> String {
        self.use_tool("thread", name, arguments).await
    }

    pub async fn use_tool(&self, server: &str, name: &str, arguments: Value) -> String {
        let message = json!({
            "jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": { "name": name, "arguments": arguments }
        });
        let answer = self.host.answer_mcp_message(server, &message).await.unwrap();

        answer["result"]["content"][0]["text"].as_str().unwrap().to_owned()
    }

    pub async fn may_use(&self, tool: &str, input: Value) -> bool {
        let decision = self
            .host
            .decide_tool_use(ToolUseRequest {
                tool_name: tool.to_owned(),
                input,
                agent_id: None,
                decision_reason: None,
            })
            .await;

        matches!(decision, ToolUseDecision::Allow { .. })
    }

    /// The folder its browser keeps screenshots in.
    pub fn evidence(&self) -> PathBuf {
        let args = &self.options.program_servers["browser"].args;
        let index = args.iter().position(|arg| arg == "--output-dir").unwrap();

        PathBuf::from(&args[index + 1])
    }
}

impl fmt::Debug for ScriptedTurn {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("ScriptedTurn")
            .field("step", &self.step())
            .field("folder", &self.folder)
            .finish_non_exhaustive()
    }
}
