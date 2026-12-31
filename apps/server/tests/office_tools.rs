mod support;

use agent_office::events::office_event::OfficeEvent;
use serde_json::{Value, json};
use support::agents::{researcher, with};
use support::chat_office::ChatOffice;

async fn start() -> ChatOffice {
    let mut office = ChatOffice::start().await;
    office.send(json!({ "text": "Morning" })).await;
    office.chat_message_from("pm-coordinator").await;

    office
}

async fn propose(office: &ChatOffice, arguments: Value) -> Value {
    let message = json!({
        "jsonrpc": "2.0",
        "id": 3,
        "method": "tools/call",
        "params": { "name": "propose_agent", "arguments": arguments }
    });
    let answer = office
        .office
        .claude
        .write_to_mcp_server(0, "office", &message)
        .await
        .unwrap();

    answer["result"].clone()
}

#[tokio::test]
async fn opens_a_proposed_agent_in_the_founders_editor_and_saves_nothing() {
    let mut office = start().await;
    let options = office.office.claude.started().remove(0);
    assert_eq!(options.mcp_servers, ["office", "log"]);

    let result = propose(
        &office,
        json!({ "roomId": "lab", "changing": null, "note": "Check the tools.", "agent": researcher() }),
    )
    .await;

    assert!(
        result["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("Nothing is saved")
    );
    let event = office
        .next_event(|event| matches!(event, OfficeEvent::AgentProposed { .. }))
        .await;
    let event = serde_json::to_value(event).unwrap();
    assert_eq!(event["type"], "roster.agent-proposed");
    assert_eq!(event["proposal"]["proposedBy"], "pm-coordinator");
    assert_eq!(event["proposal"]["note"], "Check the tools.");
    assert_eq!(event["proposal"]["existing"], Value::Null);
    assert_eq!(
        event["proposal"]["draft"],
        json!({ "roomId": "lab", "agent": researcher() })
    );
}

#[tokio::test]
async fn keeps_a_changed_agents_id_and_the_room_its_department_sits_in() {
    let mut office = start().await;
    let renamed = with(researcher(), json!({ "id": "renamed", "department": "ba" }));

    let result = propose(
        &office,
        json!({ "roomId": "lab", "changing": "ba-assistant", "note": "", "agent": renamed }),
    )
    .await;

    assert!(
        result["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("waiting for the superadmin")
    );

    let event = office
        .next_event(|event| matches!(event, OfficeEvent::AgentProposed { .. }))
        .await;
    let event = serde_json::to_value(event).unwrap();
    assert_eq!(event["proposal"]["existing"], "ba-assistant");
    assert_eq!(event["proposal"]["draft"]["roomId"], "management");
    assert_eq!(event["proposal"]["draft"]["agent"]["id"], "ba-assistant");
}

#[tokio::test]
async fn tells_the_agent_what_is_wrong_with_its_proposal() {
    let office = start().await;
    let proposal = |changes: Value| {
        with(
            json!({ "roomId": "lab", "changing": null, "note": "", "agent": researcher() }),
            changes,
        )
    };

    let unknown = propose(&office, proposal(json!({ "changing": "ghost" }))).await;
    assert_eq!(unknown["isError"], true);
    assert_eq!(
        unknown["content"][0]["text"],
        "The office has no agent called ghost to change."
    );
    let taken = with(researcher(), json!({ "id": "ba-assistant" }));
    let taken = propose(&office, proposal(json!({ "agent": taken }))).await;
    assert_eq!(taken["isError"], true);
    let wrong_tools = with(researcher(), json!({ "tools": "Read" }));
    let wrong = propose(&office, proposal(json!({ "agent": wrong_tools }))).await;
    assert_eq!(wrong["isError"], true);
    assert!(wrong["content"][0]["text"].as_str().unwrap().contains("agent.tools"));
}
