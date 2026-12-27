use std::fmt;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use agent_office::claude::agent_session::AgentSession;
use agent_office::claude::claude_error::ClaudeError;
use agent_office::claude::claude_host::ClaudeHost;
use agent_office::claude::claude_project_folder_name::claude_project_folder_name;
use agent_office::claude::claude_session_options::ClaudeSessionOptions;
use agent_office::claude::claude_starter::ClaudeStarter;
use agent_office::claude::received_message::ReceivedMessage;
use agent_office::claude::session_connection::SessionConnection;
use futures_util::future::BoxFuture;
use serde_json::{Value, json};
use tokio::sync::mpsc;

use super::find_place::find_place;
use super::scripted_turn::ScriptedTurn;

/// What an agent does when it is told something: its answer, which is text where no report is asked
/// for, or None when it never answers.
pub type Script = Arc<dyn Fn(ScriptedTurn) -> BoxFuture<'static, Option<Value>> + Send + Sync>;

type Output = mpsc::UnboundedSender<Result<ReceivedMessage, ClaudeError>>;

/// Stands in for Claude Code in the office's own work: a script plays every agent, and may change the
/// files of its folder as a real one does. It answers `set_usage`'s windows to whoever asks for them.
#[derive(Clone)]
pub struct ScriptedClaude {
    script: Script,
    turns: Arc<Mutex<Vec<ScriptedTurn>>>,
    usage: Arc<Mutex<Option<Value>>>,
}

struct ScriptedSession {
    claude: ScriptedClaude,
    options: ClaudeSessionOptions,
    host: Arc<dyn ClaudeHost>,
    session_id: String,
    output: Output,
}

impl ScriptedClaude {
    pub fn new(script: Script) -> Self {
        let claude = Self {
            script,
            turns: Arc::default(),
            usage: Arc::default(),
        };
        claude.set_usage(0.0, 0.0);

        claude
    }

    /// Both windows in percent, with resets far ahead.
    pub fn set_usage(&self, five_hour: f64, weekly: f64) {
        self.set_windows(
            json!({ "utilization": five_hour, "resets_at": "2027-01-01T05:00:00Z" }),
            json!({ "utilization": weekly, "resets_at": "2027-01-04T00:00:00Z" }),
        );
    }

    pub fn set_windows(&self, five_hour: Value, weekly: Value) {
        *self.usage.lock().unwrap() = Some(json!({
            "rate_limits_available": true,
            "rate_limits": { "five_hour": five_hour, "seven_day": weekly },
        }));
    }

    /// A plan that has no windows, such as an API key's.
    pub fn have_no_windows(&self) {
        *self.usage.lock().unwrap() = Some(json!({ "rate_limits_available": false }));
    }

    pub fn lose_usage(&self) {
        *self.usage.lock().unwrap() = None;
    }

    /// Everything the agents of steps were told, oldest first.
    pub fn turns(&self) -> Vec<ScriptedTurn> {
        self.turns.lock().unwrap().clone()
    }

    /// The kinds of the steps' turns, oldest first.
    pub fn steps(&self) -> Vec<&'static str> {
        self.turns().iter().map(ScriptedTurn::step).collect()
    }

    pub fn starter(&self) -> ClaudeStarter {
        let claude = self.clone();

        ClaudeStarter::new(move |options, host| {
            let session_id = options
                .resume
                .clone()
                .unwrap_or_else(|| uuid::Uuid::new_v4().to_string());
            if !options.is_one_off {
                keep_session(&options, &session_id);
            }
            let (output, messages) = mpsc::unbounded_channel();
            let session = ScriptedSession {
                claude: claude.clone(),
                options,
                host,
                session_id,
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
}

impl fmt::Debug for ScriptedClaude {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_struct("ScriptedClaude").finish_non_exhaustive()
    }
}

impl AgentSession for ScriptedSession {
    fn send_prompt(&self, message: Value) -> Result<(), ClaudeError> {
        let turn = ScriptedTurn {
            prompt: message["message"]["content"].as_str().unwrap_or_default().to_owned(),
            folder: self.options.cwd.clone(),
            place: find_place(&self.options.cwd),
            options: self.options.clone(),
            host: self.host.clone(),
            session_id: self.session_id.clone(),
        };
        let (output, session_id) = (self.output.clone(), self.session_id.clone());
        if self.options.is_one_off && self.options.output_schema.is_none() {
            say(&output, &session_id, None);
            return Ok(());
        }
        self.claude.turns.lock().unwrap().push(turn.clone());
        greet(&output, &session_id);
        let answer = (self.claude.script)(turn);
        tokio::spawn(async move {
            if let Some(answer) = answer.await {
                say(&output, &session_id, Some(answer));
            } else {
                output.closed().await;
            }
        });

        Ok(())
    }

    fn request(&self, request: Value) -> BoxFuture<'static, Result<Value, ClaudeError>> {
        if request["subtype"] == "set_model" {
            return Box::pin(async move { Ok(json!({ "model": request["model"] })) });
        }
        let usage = self.claude.usage.lock().unwrap().clone();

        Box::pin(async move { usage.ok_or(ClaudeError::Closed) })
    }
}

/// Claude Code's first message of a turn, which carries the session's id.
fn greet(output: &Output, session_id: &str) {
    send(
        output,
        session_id,
        json!({ "type": "system", "subtype": "init", "session_id": session_id }),
    );
}

/// Ends the turn with `answer`, after writing it as a message when it is text.
fn say(output: &Output, session_id: &str, answer: Option<Value>) {
    let text = answer.as_ref().and_then(Value::as_str).unwrap_or_default();
    if !text.is_empty() {
        send(
            output,
            session_id,
            json!({
                "type": "assistant",
                "parent_tool_use_id": null,
                "message": { "content": [{ "type": "text", "text": text }] },
                "session_id": session_id,
            }),
        );
    }
    let message = json!({
        "type": "result",
        "subtype": "success",
        "is_error": false,
        "total_cost_usd": 0.1,
        "result": text,
        "structured_output": answer,
        "session_id": session_id,
    });
    send(output, session_id, message);
}

fn send(output: &Output, session_id: &str, message: Value) {
    let message = serde_json::from_value(message).unwrap();
    let is_heard = output.send(Ok(ReceivedMessage {
        session_id: Some(session_id.to_owned()),
        message,
    }));
    drop(is_heard);
}

fn keep_session(options: &ClaudeSessionOptions, session_id: &str) {
    let folder: PathBuf = Path::new(&options.environment["CLAUDE_CONFIG_DIR"])
        .join("projects")
        .join(claude_project_folder_name(&options.cwd.canonicalize().unwrap()));
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join(format!("{session_id}.jsonl")), "{}\n").unwrap();
}
