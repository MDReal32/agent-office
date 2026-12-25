mod support;

use agent_office::events::office_event::OfficeEvent;
use agent_office::session::constants::BACKUP_MODEL_PROMPT;
use serde_json::{Value, json};
use support::chat_office::ChatOffice;
use support::copy_test_workspace::copy_test_workspace;
use support::fake_claude::{LIMIT_TEXT, LIMITED};

const AGENT_FILE: &str = ".claude/agents/ba-assistant.md";

async fn start_with_agent_settings(settings: &str) -> (tempfile::TempDir, ChatOffice) {
    let workspace = copy_test_workspace();
    let path = workspace.path().join(AGENT_FILE);
    let written = std::fs::read_to_string(&path).unwrap();
    std::fs::write(&path, written.replacen("---\n", &format!("---\n{settings}"), 1)).unwrap();
    let office = ChatOffice::start_in_workspace(workspace.path()).await;

    (workspace, office)
}

async fn finished_work(office: &mut ChatOffice) -> Value {
    let event = office
        .next_event(|event| matches!(event, OfficeEvent::WorkFinished { .. }))
        .await;

    serde_json::to_value(event).unwrap()
}

#[tokio::test]
async fn an_agent_goes_on_with_its_backup_model_when_its_own_reaches_its_limit() {
    let (_workspace, mut office) = start_with_agent_settings("model: fable\nbackup-model: opus\neffort: xhigh\n").await;

    office
        .send(json!({ "text": LIMITED, "conversationId": "ba-assistant" }))
        .await;

    let said = office.chat_message_from("ba-assistant").await;
    assert_eq!(said["text"], format!("Heard: {BACKUP_MODEL_PROMPT}"));
    assert_eq!(finished_work(&mut office).await["status"], "completed");
    let claude = &office.office.claude;
    assert_eq!(claude.changed_models(), ["opus"]);
    let started = &claude.started()[0];
    assert_eq!(started.backup_model.as_deref(), Some("opus"));
    assert_eq!(started.effort.unwrap().as_str(), "xhigh");
}

#[tokio::test]
async fn an_agent_without_another_model_says_its_limit_is_reached() {
    for settings in ["model: fable\n", "model: opus\nbackup-model: opus\n"] {
        let (_workspace, mut office) = start_with_agent_settings(settings).await;

        office
            .send(json!({ "text": LIMITED, "conversationId": "ba-assistant" }))
            .await;

        assert_eq!(office.chat_message_from("ba-assistant").await["text"], LIMIT_TEXT);
        assert_eq!(finished_work(&mut office).await["status"], "failed");
        assert!(office.office.claude.changed_models().is_empty());
        assert_eq!(office.office.claude.started()[0].backup_model, None);
    }
}

#[tokio::test]
async fn an_agents_new_backup_model_counts_from_its_next_start() {
    let (workspace, mut office) = start_with_agent_settings("model: fable\n").await;
    let path = workspace.path().join(AGENT_FILE);
    let written = std::fs::read_to_string(&path).unwrap();
    std::fs::write(&path, written.replacen("---\n", "---\nbackup-model: sonnet\n", 1)).unwrap();

    office
        .send(json!({ "text": LIMITED, "conversationId": "ba-assistant" }))
        .await;
    office.chat_message_from("ba-assistant").await;

    assert_eq!(office.office.claude.changed_models(), ["sonnet"]);
}
