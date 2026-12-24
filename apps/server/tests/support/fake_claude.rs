use std::fmt;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use agent_office::claude::agent_session::AgentSession;
use agent_office::claude::claude_error::ClaudeError;
use agent_office::claude::claude_host::ClaudeHost;
use agent_office::claude::claude_project_folder_name::claude_project_folder_name;
use agent_office::claude::claude_session_options::ClaudeSessionOptions;
use agent_office::claude::claude_starter::ClaudeStarter;
use agent_office::claude::messages::claude_message::ClaudeMessage;
use agent_office::claude::received_message::ReceivedMessage;
use agent_office::claude::session_connection::SessionConnection;
use agent_office::claude::tool_use_decision::ToolUseDecision;
use agent_office::claude::tool_use_request::ToolUseRequest;
use futures_util::future::BoxFuture;
use serde_json::{Value, json};
use tokio::sync::mpsc;

type WeakOutput = mpsc::WeakUnboundedSender<Result<ReceivedMessage, ClaudeError>>;

/// Stands in for Claude Code: it keeps each session's options and every prompt, and answers each
/// prompt with `Heard: <text>` and the end of the turn, as Claude Code writes them. `HANG` starts a
/// turn that never ends. A session asked for an answer in a form gets `set_answer`'s, and one asked for
/// the plan's usage `set_usage`'s. Sessions are kept in `CLAUDE_CONFIG_DIR`, so they can be resumed.
#[derive(Clone, Default)]
pub struct FakeClaude {
    started: Arc<Mutex<Vec<ClaudeSessionOptions>>>,
    hosts: Arc<Mutex<Vec<Arc<dyn ClaudeHost>>>>,
    prompts: Arc<Mutex<Vec<Value>>>,
    outputs: Arc<Mutex<Vec<WeakOutput>>>,
    answer: Arc<Mutex<Value>>,
    usage: Arc<Mutex<Value>>,
    usage_requests: Arc<AtomicUsize>,
}

pub const HANG: &str = "hang";

struct FakeSession {
    session_id: String,
    prompts: Arc<Mutex<Vec<Value>>>,
    output: mpsc::UnboundedSender<Result<ReceivedMessage, ClaudeError>>,
    answer: Option<Value>,
    usage: Value,
    usage_requests: Arc<AtomicUsize>,
}

impl FakeClaude {
    pub fn starter(&self) -> ClaudeStarter {
        let fake = self.clone();

        ClaudeStarter::new(move |options, host| {
            fake.hosts.lock().unwrap().push(host);
            let mut started = fake.started.lock().unwrap();
            let session_id = options
                .resume
                .clone()
                .unwrap_or_else(|| format!("fake-session-{}", started.len() + 1));
            if !options.is_one_off {
                keep_session(&options, &session_id);
            }
            let answer = options
                .output_schema
                .is_some()
                .then(|| fake.answer.lock().unwrap().clone());
            started.push(options);
            let (output, messages) = mpsc::unbounded_channel();
            fake.outputs.lock().unwrap().push(output.downgrade());
            let session = FakeSession {
                session_id,
                prompts: fake.prompts.clone(),
                output,
                answer,
                usage: fake.usage.lock().unwrap().clone(),
                usage_requests: fake.usage_requests.clone(),
            };
            Box::pin(async move {
                Ok(SessionConnection {
                    session: Arc::new(session),
                    messages,
                })
            })
        })
    }

    pub fn started(&self) -> Vec<ClaudeSessionOptions> {
        self.started.lock().unwrap().clone()
    }

    pub fn prompts(&self) -> Vec<Value> {
        self.prompts.lock().unwrap().clone()
    }

    /// The structured answer every one-off session gives from now on.
    pub fn set_answer(&self, answer: Value) {
        *self.answer.lock().unwrap() = answer;
    }

    /// What every session started from now on answers when asked for the plan's usage.
    pub fn set_usage(&self, usage: Value) {
        *self.usage.lock().unwrap() = usage;
    }

    pub fn usage_requests(&self) -> usize {
        self.usage_requests.load(Ordering::Relaxed)
    }

    /// What the office answers when the `index`th session started writes to one of its MCP servers.
    pub fn write_to_mcp_server(&self, index: usize, server_name: &str, message: &Value) -> Result<Value, String> {
        let host = self.hosts.lock().unwrap()[index].clone();

        host.answer_mcp_message(server_name, message)
    }

    /// Whether the office still holds the `index`th session started.
    pub fn is_open(&self, index: usize) -> bool {
        self.outputs.lock().unwrap()[index].upgrade().is_some()
    }

    /// Stops the `index`th session started, as a crash of Claude Code would.
    pub fn crash(&self, index: usize) {
        let output = self.outputs.lock().unwrap()[index].upgrade().unwrap();
        output.send(Err(ClaudeError::Closed)).unwrap();
    }

    /// What the office answers when the `index`th session started asks to use a tool.
    pub async fn ask_to_use_tool(&self, index: usize, request: ToolUseRequest) -> ToolUseDecision {
        let host = self.hosts.lock().unwrap()[index].clone();

        host.decide_tool_use(request).await
    }
}

fn keep_session(options: &ClaudeSessionOptions, session_id: &str) {
    let folder = Path::new(&options.environment["CLAUDE_CONFIG_DIR"])
        .join("projects")
        .join(claude_project_folder_name(&options.cwd.canonicalize().unwrap()));
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join(format!("{session_id}.jsonl")), "{}\n").unwrap();
}

impl fmt::Debug for FakeClaude {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("FakeClaude")
            .field("started", &self.started)
            .finish_non_exhaustive()
    }
}

impl FakeSession {
    fn say(&self, message: Value) {
        let received = ReceivedMessage {
            session_id: Some(self.session_id.clone()),
            message: serde_json::from_value::<ClaudeMessage>(message).unwrap(),
        };
        self.output.send(Ok(received)).unwrap();
    }
}

impl AgentSession for FakeSession {
    fn send_prompt(&self, message: Value) -> Result<(), ClaudeError> {
        let text = message["message"]["content"].as_str().unwrap_or("an image").to_owned();
        self.prompts.lock().unwrap().push(message);
        if text == HANG {
            return Ok(());
        }
        if let Some(answer) = &self.answer {
            self.say(json!({
                "type": "result",
                "subtype": "success",
                "is_error": false,
                "total_cost_usd": 0.1,
                "result": "",
                "structured_output": answer,
                "session_id": self.session_id,
            }));
            return Ok(());
        }
        self.say(json!({
            "type": "stream_event",
            "event": { "type": "content_block_delta", "index": 0, "delta": { "type": "text_delta", "text": "Heard" } },
            "parent_tool_use_id": null,
            "session_id": self.session_id,
        }));
        self.say(json!({
            "type": "assistant",
            "message": { "role": "assistant", "content": [{ "type": "text", "text": format!("Heard: {text}") }] },
            "parent_tool_use_id": null,
            "session_id": self.session_id,
        }));
        self.say(json!({
            "type": "result",
            "subtype": "success",
            "is_error": false,
            "total_cost_usd": 0.25,
            "result": format!("Heard: {text}"),
            "session_id": self.session_id,
        }));

        Ok(())
    }

    fn request(&self, _request: Value) -> BoxFuture<'static, Result<Value, ClaudeError>> {
        self.usage_requests.fetch_add(1, Ordering::Relaxed);
        let usage = self.usage.clone();

        Box::pin(async move { Ok(usage) })
    }
}
