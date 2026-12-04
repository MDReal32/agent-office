use std::fmt;
use std::sync::{Arc, Mutex};

use agent_office::claude::agent_session::AgentSession;
use agent_office::claude::claude_error::ClaudeError;
use agent_office::claude::claude_host::ClaudeHost;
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

/// Stands in for Claude Code: it keeps each session's options and every prompt, and answers each
/// prompt with `Heard: <text>` and the end of the turn, as Claude Code writes them.
#[derive(Clone, Default)]
pub struct FakeClaude {
    started: Arc<Mutex<Vec<ClaudeSessionOptions>>>,
    hosts: Arc<Mutex<Vec<Arc<dyn ClaudeHost>>>>,
    prompts: Arc<Mutex<Vec<Value>>>,
}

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
            started.push(options);
            let (output, messages) = mpsc::unbounded_channel();
            let session = FakeSession {
                session_id: format!("fake-session-{}", started.len()),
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

    /// What the office answers when the `index`th session started asks to use a tool.
    pub async fn ask_to_use_tool(&self, index: usize, request: ToolUseRequest) -> ToolUseDecision {
        let host = self.hosts.lock().unwrap()[index].clone();

        host.decide_tool_use(request).await
    }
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
