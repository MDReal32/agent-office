mod support;

use std::time::Duration;

use agent_office::activity::hook_activity::HookActivity;
use agent_office::claude::tool_use_decision::ToolUseDecision;
use agent_office::claude::tool_use_request::ToolUseRequest;
use agent_office::events::office_event::OfficeEvent;
use agent_office::events::work_finished_status::WorkFinishedStatus;
use serde_json::{Value, json};
use support::chat_office::ChatOffice;
use support::copy_test_workspace::copy_test_workspace;
use tempfile::TempDir;

const WRITER: &str = "hr-policy";

/// The office over a workspace whose `writers` name HR's policy agent, asking for a clean checkout.
struct WriterOffice {
    chat: ChatOffice,
    workspace: TempDir,
}

impl WriterOffice {
    async fn start() -> Self {
        let workspace = copy_test_workspace();
        std::fs::write(
            workspace.path().join(".claude/agents/hr-policy.md"),
            "---\nname: hr-policy\ndescription: Keeps the roles' rules\ndepartment: hr\n---\n\nYou keep the rules.\n",
        )
        .unwrap();
        let chat = ChatOffice::start_in_workspace(workspace.path()).await;

        Self { chat, workspace }
    }

    async fn ask(&self, text: &str) {
        let (status, body) = self.chat.send(json!({ "text": text, "conversationId": WRITER })).await;
        assert_eq!(status, 202, "{body}");
        settle().await;
    }

    fn start_work(&self, actor_id: &str) {
        self.chat.office.events().publish(OfficeEvent::WorkStarted {
            actor_id: actor_id.to_owned(),
            task_id: "other-task".to_owned(),
            assignment: "Other work".to_owned(),
        });
    }

    fn finish_work(&self, actor_id: &str) {
        self.chat.office.events().publish(OfficeEvent::WorkFinished {
            actor_id: actor_id.to_owned(),
            task_id: "other-task".to_owned(),
            status: WorkFinishedStatus::Completed,
            summary: String::new(),
            usage: None,
            session_id: None,
        });
    }

    /// Reports what a session outside the office did, as its hook does.
    fn report(&self, activity: Value) {
        let activity: HookActivity = serde_json::from_value(activity).unwrap();
        self.chat.office.state.activity.record(&activity).unwrap();
    }

    /// How many sessions the writer has been started in.
    fn writer_sessions(&self) -> usize {
        self.chat
            .office
            .claude
            .started()
            .iter()
            .filter(|options| options.agent.as_deref() == Some(WRITER))
            .count()
    }

    /// What the writer was given to do, in order.
    fn prompts(&self) -> Vec<Value> {
        self.chat
            .office
            .claude
            .prompts()
            .iter()
            .map(|prompt| prompt["message"]["content"].clone())
            .collect()
    }

    /// What the writer has said so far, as the chat keeps it.
    fn said(&self) -> Vec<String> {
        self.chat
            .office
            .events()
            .subscribe()
            .replay
            .into_iter()
            .filter_map(|event| match event {
                OfficeEvent::ChatMessage(message) if message.actor_id == WRITER => {
                    assert_eq!(message.conversation_id.as_deref(), Some(WRITER));
                    Some(message.text)
                }
                _ => None,
            })
            .collect()
    }
}

/// Lets every task that can go on go on.
async fn settle() {
    for _ in 0..50 {
        tokio::task::yield_now().await;
    }
}

fn outside_tool_use(session_id: &str) -> Value {
    json!({
        "hook_event_name": "PreToolUse", "session_id": session_id, "tool_name": "Bash", "tool_use_id": "toolu_1"
    })
}

fn waiting_for(reasons: &str) -> String {
    format!("I will start once nothing else is working and the checkout is clean and pushed. Waiting for: {reasons}.")
}

#[tokio::test]
async fn starts_a_request_at_once_when_the_office_is_free() {
    let office = WriterOffice::start().await;

    office.ask("Add a legal role").await;

    assert_eq!(office.writer_sessions(), 1);
    assert_eq!(office.said(), ["Heard: Add a legal role"]);
    let started = office.chat.office.claude.started();
    let instructions = &started.last().unwrap().append_system_prompt;
    assert!(
        instructions.contains("only files inside `.claude/agents`"),
        "{instructions}"
    );
}

#[tokio::test]
async fn holds_a_request_while_another_actor_works_and_says_once_what_it_waits_for() {
    let office = WriterOffice::start().await;
    office.start_work("ba-assistant");

    office.ask("Add a legal role").await;
    office.start_work("Explore");
    settle().await;

    assert_eq!(office.writer_sessions(), 0);
    let said = office.said();
    assert_eq!(said.len(), 1, "{said:?}");
    assert!(said[0].contains("(ba-assistant) is working."), "{said:?}");
}

#[tokio::test]
async fn starts_a_request_once_a_session_outside_the_office_is_interrupted_or_closed() {
    for event in ["Interrupt", "SessionEnd"] {
        let office = WriterOffice::start().await;
        office.report(outside_tool_use("s1"));
        office.ask("Add a legal role").await;
        assert_eq!(office.writer_sessions(), 0, "{event}");

        office.report(json!({ "hook_event_name": event, "session_id": "s1" }));
        settle().await;

        assert_eq!(office.writer_sessions(), 1, "{event}");
    }
}

#[tokio::test]
async fn starts_a_request_once_a_session_outside_the_office_has_been_silent_for_long() {
    let office = WriterOffice::start().await;
    tokio::time::pause();
    office.report(outside_tool_use("s1"));
    office.ask("Add a legal role").await;

    tokio::time::sleep(Duration::from_mins(10)).await;
    office.report(outside_tool_use("s1"));
    tokio::time::sleep(Duration::from_mins(10)).await;
    assert_eq!(office.writer_sessions(), 0);
    tokio::time::sleep(Duration::from_mins(10)).await;

    assert_eq!(office.writer_sessions(), 1);
}

#[tokio::test]
async fn holds_a_request_while_the_checkout_is_not_clean_and_pushed() {
    let office = WriterOffice::start().await;
    office.chat.office.programs.set_checkout_status("## feat/x\n M a.ts");

    office.ask("Add a legal role").await;

    assert_eq!(office.writer_sessions(), 0);
    assert_eq!(
        office.said(),
        [waiting_for(
            "the checkout has uncommitted changes; the branch has no upstream"
        )]
    );
}

#[tokio::test]
async fn holds_a_request_when_the_checkout_cannot_be_read() {
    let office = WriterOffice::start().await;
    office.chat.office.programs.fail("git status");

    office.ask("Add a legal role").await;

    assert_eq!(office.writer_sessions(), 0);
    assert_eq!(office.said(), [waiting_for("the checkout's state could not be read")]);
}

#[tokio::test]
async fn delivers_the_held_requests_in_order_once_the_office_is_free() {
    let office = WriterOffice::start().await;
    office.start_work("Explore");
    office.ask("First request").await;
    office.ask("Second request").await;
    assert_eq!(office.said().len(), 2);

    office.finish_work("Explore");
    settle().await;

    assert_eq!(office.writer_sessions(), 1);
    assert_eq!(office.prompts(), ["First request", "Second request"]);
}

#[tokio::test]
async fn looks_again_on_an_interval_since_the_checkout_changes_without_an_event() {
    let office = WriterOffice::start().await;
    let programs = &office.chat.office.programs;
    programs.set_checkout_status("## main...origin/main [ahead 1]");
    tokio::time::pause();
    office.ask("Add a legal role").await;
    assert_eq!(office.writer_sessions(), 0);

    programs.set_checkout_status("## main...origin/main");
    tokio::time::advance(Duration::from_secs(16)).await;
    settle().await;

    assert_eq!(office.writer_sessions(), 1);
}

#[tokio::test]
async fn lets_a_request_through_at_once_when_the_writer_is_already_working() {
    let office = WriterOffice::start().await;
    office.chat.office.programs.set_checkout_status("## feat/x\n M a.ts");
    office.start_work(WRITER);

    office.ask("And one more thing").await;

    assert_eq!(office.writer_sessions(), 1);
}

#[tokio::test]
async fn never_holds_another_agent_request() {
    let office = WriterOffice::start().await;
    office.chat.office.programs.set_checkout_status("## feat/x\n M a.ts");
    office.start_work("Explore");

    let (status, _) = office
        .chat
        .send(json!({ "text": "Check the ports", "conversationId": "ba-assistant" }))
        .await;
    settle().await;

    assert_eq!(status, 202);
    assert_eq!(office.prompts(), ["Check the ports"]);
}

#[tokio::test]
async fn lets_only_the_writer_change_what_its_entry_allows() {
    let office = WriterOffice::start().await;
    office.ask("Add a legal role").await;
    office.chat.send(json!({ "text": "Morning" })).await;
    settle().await;
    let write = ToolUseRequest {
        tool_name: "Write".to_owned(),
        input: json!({ "file_path": office.workspace.path().join(".claude/agents/legal.md") }),
        agent_id: None,
        decision_reason: None,
    };
    let claude = &office.chat.office.claude;

    let writer = claude.ask_to_use_tool(0, write.clone()).await;
    let pm = claude.ask_to_use_tool(1, write.clone()).await;

    assert!(matches!(pm, ToolUseDecision::Deny { .. }));
    assert_eq!(
        writer,
        ToolUseDecision::Allow {
            updated_input: write.input
        }
    );
}
