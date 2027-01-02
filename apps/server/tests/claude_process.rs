use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use agent_office::claude::claude_host::ClaudeHost;
use agent_office::claude::claude_process_starter::claude_process_starter;
use agent_office::claude::claude_session_options::ClaudeSessionOptions;
use agent_office::claude::messages::claude_message::ClaudeMessage;
use agent_office::claude::messages::content_block::ContentBlock;
use agent_office::claude::tool_use_decision::ToolUseDecision;
use agent_office::claude::tool_use_request::ToolUseRequest;
use agent_office::claude::user_message::user_message;
use agent_office::launch::bring_claude_code::bring_claude_code;
use futures_util::future::BoxFuture;

#[derive(Default)]
struct DenyingHost {
    asked: Mutex<Vec<String>>,
}

impl ClaudeHost for DenyingHost {
    fn decide_tool_use(&self, request: ToolUseRequest) -> BoxFuture<'static, ToolUseDecision> {
        self.asked.lock().unwrap().push(request.tool_name);

        Box::pin(async {
            ToolUseDecision::Deny {
                message: "Denied by the test.".to_owned(),
            }
        })
    }
}

/// Talks to the office's own Claude Code, downloaded when it is missing, with the machine's own login, so it runs only when asked:
/// `cargo test --test claude_process -- --ignored`.
#[tokio::test]
#[ignore = "runs the real Claude Code and spends a little of the machine's Claude usage"]
async fn drives_claude_code_and_answers_its_tool_use_requests() {
    let environment: HashMap<String, String> = std::env::vars().filter(|(name, _)| name != "CLAUDECODE").collect();
    let workspace = tempfile::tempdir().unwrap();
    let host = Arc::new(DenyingHost::default());
    let starter = claude_process_starter(bring_claude_code().await.unwrap());
    let options = ClaudeSessionOptions {
        cwd: workspace.path().to_path_buf(),
        environment,
        setting_sources: vec!["project".to_owned()],
        model: Some("haiku".to_owned()),
        append_system_prompt: "You are being tested. Follow the instructions exactly.".to_owned(),
        include_partial_messages: true,
        ..ClaudeSessionOptions::default()
    };
    let mut connection = starter.start(options, host.clone()).await.unwrap();

    connection
        .session
        .send_prompt(user_message(
            "Run the Bash command `touch made-by-test` once. If it is denied, reply with exactly: denied",
            &[],
        ))
        .unwrap();

    let mut texts = Vec::new();
    let mut session_id = None;
    let finished = tokio::time::timeout(Duration::from_secs(120), async {
        while let Some(received) = connection.messages.recv().await {
            let received = received.unwrap();
            session_id = received.session_id.or(session_id.take());
            match received.message {
                ClaudeMessage::Assistant(assistant) => {
                    for block in assistant.message.content {
                        if let ContentBlock::Text { text } = block {
                            texts.push(text);
                        }
                    }
                }
                ClaudeMessage::Result(result) => return result,
                _ => {}
            }
        }
        panic!("the session ended before its turn did");
    })
    .await
    .unwrap();

    assert!(!finished.is_error, "{finished:?}");
    assert!(session_id.is_some());
    assert_eq!(*host.asked.lock().unwrap(), ["Bash"]);
    assert!(!workspace.path().join("made-by-test").exists());
    assert!(texts.join(" ").to_lowercase().contains("denied"), "{texts:?}");
}
