use std::fmt;
use std::path::Path;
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
/// turn that never ends. Sessions are kept in `CLAUDE_CONFIG_DIR`, so they can be resumed.
#[derive(Clone, Default)]
pub struct FakeClaude {
    started: Arc<Mutex<Vec<ClaudeSessionOptions>>>,
    hosts: Arc<Mutex<Vec<Arc<dyn ClaudeHost>>>>,
    prompts: Arc<Mutex<Vec<Value>>>,
    outputs: Arc<Mutex<Vec<WeakOutput>>>,
}

pub const HANG: &str = "hang";

struct FakeSession {
    session_id: String,
    prompts: Arc<Mutex<Vec<Value>>>,
    output: mpsc::UnboundedSender<Result<ReceivedMessage, ClaudeError>>,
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
            keep_session(&options, &session_id);
            started.push(options);
            let (output, messages) = mpsc::unbounded_channel();
            fake.outputs.lock().unwrap().push(output.downgrade());
            let session = FakeSession {
                session_id,
                prompts: fake.prompts.clone(),
                output,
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
        Box::pin(async { Ok(json!({})) })
    }
}
