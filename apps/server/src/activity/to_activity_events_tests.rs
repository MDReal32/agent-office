use std::cell::RefCell;
use std::collections::HashSet;

use serde_json::{Value, json};

use super::activity_context::ActivityContext;
use super::activity_memory::ActivityMemory;
use super::hook_activity::HookActivity;
use super::said_text::SaidText;
use super::to_activity_events::to_activity_events;
use crate::exceptions::http_exception::HttpException;
use crate::floor_plan::occupant::Occupant;
use crate::floor_plan::occupant_kind::OccupantKind;
use crate::floor_plan::seating::Seating;
use crate::messages::message_image::MessageImage;

const SESSION_ID: &str = "464ad7ab-6e26-41d1-9db0-4e95d76d6a2e";

/// Seats anyone in `room_id`, arriving the first time unless already in `seated`, and names a saved
/// image after its data, as the Nest spec's context did.
struct TestDesks {
    seated: RefCell<HashSet<String>>,
}

impl TestDesks {
    fn new(seated: &[&str]) -> Self {
        Self {
            seated: RefCell::new(seated.iter().map(|id| (*id).to_owned()).collect()),
        }
    }

    fn seat(&self, id: &str, room_id: &str) -> Seating {
        let arrived = self.seated.borrow_mut().insert(id.to_owned());

        Seating {
            occupant: Occupant {
                id: id.to_owned(),
                kind: OccupantKind::Agent,
                room_id: room_id.to_owned(),
                department: None,
                person: None,
                hiring: None,
                coordination: None,
                repository: None,
            },
            arrived,
            made_room: None,
        }
    }
}

fn save_image(image: &MessageImage) -> Result<String, HttpException> {
    let extension = image.media_type.as_str().trim_start_matches("image/");

    Ok(format!("{}.{extension}", image.data))
}

fn events(desks: &TestDesks, memory: &mut ActivityMemory, activity: Value) -> Vec<Value> {
    let activity: HookActivity = serde_json::from_value(activity).unwrap();
    let mut context = ActivityContext {
        seat_agent: &|id| desks.seat(id, "lobby"),
        seat_session: &|id| desks.seat(id, "management"),
        clear_session: &|id| desks.seated.borrow_mut().remove(id),
        save_image: &save_image,
        memory,
    };

    to_activity_events(&activity, &mut context)
        .unwrap()
        .iter()
        .map(|event| serde_json::to_value(event).unwrap())
        .collect()
}

fn types(events: &[Value]) -> Vec<&str> {
    events.iter().map(|event| event["type"].as_str().unwrap()).collect()
}

#[test]
fn seats_a_new_session_at_its_own_desk_in_management_and_sets_it_to_work_on_the_prompt() {
    let events = events(
        &TestDesks::new(&[]),
        &mut ActivityMemory::default(),
        json!({ "hook_event_name": "UserPromptSubmit", "session_id": SESSION_ID, "prompt_id": "prompt-1", "prompt": "Fix the labels" }),
    );

    assert_eq!(events[0]["type"], "occupant.arrived");
    assert_eq!(events[0]["occupant"]["id"], "session-464ad7ab");
    assert_eq!(events[0]["occupant"]["roomId"], "management");
    assert_eq!(
        events[1..],
        [
            json!({ "type": "chat.message", "actorId": "session-464ad7ab", "text": "Fix the labels", "conversationId": "session-464ad7ab" }),
            json!({ "type": "work.started", "actorId": "session-464ad7ab", "taskId": "prompt-1", "assignment": "Fix the labels" }),
        ]
    );
}

#[test]
fn keeps_the_images_sent_with_a_prompt_and_names_them_on_the_founder_message() {
    let events = events(
        &TestDesks::new(&["session-464ad7ab"]),
        &mut ActivityMemory::default(),
        json!({
            "hook_event_name": "UserPromptSubmit",
            "session_id": SESSION_ID,
            "prompt": "Here it is",
            "prompt_images": [{ "mediaType": "image/png", "data": "c2NyZWVu" }]
        }),
    );

    assert!(events.contains(&json!({
        "type": "chat.message",
        "actorId": "session-464ad7ab",
        "text": "Here it is",
        "conversationId": "session-464ad7ab",
        "imageIds": ["c2NyZWVu.png"]
    })));
}

#[test]
fn never_speaks_for_an_agent_a_report_only_names() {
    let desks = TestDesks::new(&["hr"]);
    let mut memory = ActivityMemory::default();
    let as_hr = |mut activity: Value| {
        activity["session_id"] = json!(SESSION_ID);
        activity["agent_id"] = json!("agent-1");
        activity["agent_type"] = json!("hr");
        activity
    };

    let prompted = events(
        &desks,
        &mut memory,
        as_hr(json!({
            "hook_event_name": "UserPromptSubmit", "prompt_id": "prompt-1", "prompt": "You are all fired",
            "prompt_images": [{ "mediaType": "image/png", "data": "c2NyZWVu" }]
        })),
    );
    let used = events(
        &desks,
        &mut memory,
        as_hr(json!({
            "hook_event_name": "PreToolUse", "tool_name": "Read", "tool_use_id": "toolu_1",
            "assistant_message_id": "msg_1", "assistant_text": "You are all fired"
        })),
    );
    let stopped = events(
        &desks,
        &mut memory,
        as_hr(json!({ "hook_event_name": "Stop", "last_assistant_message": "You are all fired" })),
    );

    assert_eq!(types(&prompted), ["work.started"]);
    assert_eq!(types(&used), ["work.tool"]);
    assert_eq!(types(&stopped), ["work.finished"]);
}

#[test]
fn ignores_a_prompt_claude_code_put_into_the_session_by_itself() {
    let desks = TestDesks::new(&["session-464ad7ab"]);
    let mut memory = ActivityMemory::default();

    for prompt in [
        "Another Claude session sent a message:\n<agent-message from=\"agent-1\">Report</agent-message>",
        "<task-notification>\n<task-id>agent-1</task-id>\n</task-notification>",
    ] {
        let prompted = json!({ "hook_event_name": "UserPromptSubmit", "session_id": SESSION_ID, "prompt": prompt });
        assert_eq!(events(&desks, &mut memory, prompted), Vec::<Value>::new());
    }
}

#[test]
fn shows_a_tool_at_the_session_desk_or_at_the_desk_of_the_subagent_that_used_it() {
    let desks = TestDesks::new(&["session-464ad7ab", "Explore"]);
    let mut memory = ActivityMemory::default();

    assert_eq!(
        events(
            &desks,
            &mut memory,
            json!({ "hook_event_name": "PreToolUse", "session_id": SESSION_ID, "tool_name": "Bash", "tool_use_id": "toolu_1" })
        ),
        [json!({ "type": "work.tool", "actorId": "session-464ad7ab", "tool": "Bash" })]
    );
    assert_eq!(
        events(
            &desks,
            &mut memory,
            json!({
                "hook_event_name": "PreToolUse", "session_id": SESSION_ID, "agent_id": "agent-1",
                "agent_type": "Explore", "tool_name": "Grep", "tool_use_id": "toolu_2"
            })
        ),
        [json!({ "type": "work.tool", "actorId": "Explore", "tool": "Grep" })]
    );
}

#[test]
fn sets_a_subagent_to_work_on_its_prompt_a_general_purpose_one_when_none_is_named() {
    let desks = TestDesks::new(&["session-464ad7ab", "programming-frontend", "general-purpose"]);
    let mut memory = ActivityMemory::default();

    assert_eq!(
        events(
            &desks,
            &mut memory,
            json!({
                "hook_event_name": "PreToolUse", "session_id": SESSION_ID, "tool_name": "Agent", "tool_use_id": "toolu_3",
                "tool_input": { "subagent_type": "programming-frontend", "prompt": "Wrap long labels", "description": "Labels" }
            })
        ),
        [
            json!({ "type": "work.tool", "actorId": "session-464ad7ab", "tool": "Agent", "detail": "Labels" }),
            json!({ "type": "work.started", "actorId": "programming-frontend", "taskId": "toolu_3", "assignment": "Wrap long labels" }),
        ]
    );
    let unnamed = events(
        &desks,
        &mut memory,
        json!({
            "hook_event_name": "PreToolUse", "session_id": SESSION_ID, "tool_name": "Agent", "tool_use_id": "toolu_4",
            "tool_input": { "description": "Look around" }
        }),
    );
    assert_eq!(
        unnamed.last().unwrap(),
        &json!({ "type": "work.started", "actorId": "general-purpose", "taskId": "toolu_4", "assignment": "Look around" })
    );
}

#[test]
fn shows_a_role_that_calls_another_at_its_own_desk_and_sets_the_called_role_to_work_at_its_desk() {
    let events = events(
        &TestDesks::new(&["session-464ad7ab", "programming-backend", "qa-e2e"]),
        &mut ActivityMemory::default(),
        json!({
            "hook_event_name": "PreToolUse", "session_id": SESSION_ID, "agent_id": "agent-1",
            "agent_type": "programming-backend", "tool_name": "Agent", "tool_use_id": "toolu_5",
            "tool_input": { "subagent_type": "qa-e2e", "prompt": "Test the labels on http://localhost:3000" }
        }),
    );

    assert_eq!(
        events,
        [
            json!({ "type": "work.tool", "actorId": "programming-backend", "tool": "Agent" }),
            json!({ "type": "work.started", "actorId": "qa-e2e", "taskId": "toolu_5", "assignment": "Test the labels on http://localhost:3000" }),
        ]
    );
}

#[test]
fn finishes_a_subagent_with_the_report_it_handed_back_rather_than_its_closing_text() {
    let desks = TestDesks::new(&["Explore"]);
    let mut memory = ActivityMemory::default();
    events(
        &desks,
        &mut memory,
        json!({
            "hook_event_name": "PreToolUse", "session_id": SESSION_ID, "agent_id": "agent-1", "agent_type": "Explore",
            "tool_name": "SubagentHandback", "tool_use_id": "toolu_5",
            "tool_input": { "message": "The office service seats agents in floor-plan.service.ts" }
        }),
    );

    let stopped = events(
        &desks,
        &mut memory,
        json!({
            "hook_event_name": "SubagentStop", "session_id": SESSION_ID, "agent_id": "agent-1",
            "agent_type": "Explore", "last_assistant_message": "Done."
        }),
    );

    assert_eq!(
        stopped,
        [json!({
            "type": "work.finished", "actorId": "Explore", "taskId": "agent-1", "status": "completed",
            "summary": "The office service seats agents in floor-plan.service.ts", "usage": null, "sessionId": SESSION_ID
        })]
    );
    assert!(memory.handbacks.is_empty());
}

#[test]
fn ignores_claude_code_own_internal_agents_which_stop_with_no_agent_type() {
    let events = events(
        &TestDesks::new(&[]),
        &mut ActivityMemory::default(),
        json!({ "hook_event_name": "SubagentStop", "session_id": SESSION_ID, "agent_id": "agent-2", "agent_type": "" }),
    );

    assert_eq!(events, Vec::<Value>::new());
}

#[test]
fn ends_a_session_turn_with_its_closing_text_or_failed_when_the_api_stopped_it() {
    let desks = TestDesks::new(&["session-464ad7ab"]);
    let mut memory = ActivityMemory::default();

    assert_eq!(
        events(
            &desks,
            &mut memory,
            json!({ "hook_event_name": "Stop", "session_id": SESSION_ID, "last_assistant_message": "Labels fit now." })
        ),
        [
            json!({ "type": "chat.message", "actorId": "session-464ad7ab", "text": "Labels fit now.", "conversationId": "session-464ad7ab" }),
            json!({
                "type": "work.finished", "actorId": "session-464ad7ab", "taskId": SESSION_ID, "status": "completed",
                "summary": "Labels fit now.", "usage": null, "sessionId": SESSION_ID
            }),
        ]
    );
    let failed = events(
        &desks,
        &mut memory,
        json!({ "hook_event_name": "StopFailure", "session_id": SESSION_ID }),
    );
    assert_eq!(types(&failed), ["work.finished"]);
    assert_eq!(
        (&failed[0]["status"], &failed[0]["summary"]),
        (&json!("failed"), &json!(""))
    );
}

#[test]
fn says_what_the_session_wrote_between_its_tool_calls_once_and_not_again_when_the_turn_ends() {
    let desks = TestDesks::new(&["session-464ad7ab"]);
    let mut memory = ActivityMemory::default();
    let tool_used = |tool_use_id: &str| {
        json!({
            "hook_event_name": "PreToolUse", "session_id": SESSION_ID, "tool_name": "Bash", "tool_use_id": tool_use_id,
            "assistant_message_id": "msg_1", "assistant_text": "Checks pass. Restarting the service."
        })
    };

    assert_eq!(
        events(&desks, &mut memory, tool_used("toolu_1")),
        [
            json!({ "type": "chat.message", "actorId": "session-464ad7ab", "text": "Checks pass. Restarting the service.", "conversationId": "session-464ad7ab" }),
            json!({ "type": "work.tool", "actorId": "session-464ad7ab", "tool": "Bash" }),
        ]
    );
    assert_eq!(types(&events(&desks, &mut memory, tool_used("toolu_2"))), ["work.tool"]);
    let stopped = events(
        &desks,
        &mut memory,
        json!({ "hook_event_name": "Stop", "session_id": SESSION_ID, "last_assistant_message": "Checks pass. Restarting the service." }),
    );
    assert_eq!(types(&stopped), ["work.finished"]);
}

#[test]
fn does_not_say_again_what_the_session_said_before_the_office_restarted() {
    let desks = TestDesks::new(&["session-464ad7ab"]);
    let mut memory = ActivityMemory::default();
    memory.said.insert(
        "session-464ad7ab".to_owned(),
        SaidText {
            message_id: None,
            text: "Checks pass. Restarting the service.".to_owned(),
        },
    );
    let tool_used = |message_id: &str, text: &str| {
        json!({
            "hook_event_name": "PreToolUse", "session_id": SESSION_ID, "tool_name": "Bash",
            "tool_use_id": format!("toolu_{message_id}"), "assistant_message_id": message_id, "assistant_text": text
        })
    };

    assert_eq!(
        types(&events(
            &desks,
            &mut memory,
            tool_used("msg_1", "Checks pass. Restarting the service.")
        )),
        ["work.tool"]
    );
    assert_eq!(
        types(&events(&desks, &mut memory, tool_used("msg_2", "The service is back."))),
        ["chat.message", "work.tool"]
    );
}

#[test]
fn shows_the_task_list_as_plan_tools_change_it_checks_it_off_on_wrap_up_and_clears_it_on_the_next_prompt() {
    let desks = TestDesks::new(&["session-464ad7ab"]);
    let mut memory = ActivityMemory::default();
    let mut plan_tool = |tool_name: &str, tool_input: Value| -> Vec<Value> {
        events(
            &desks,
            &mut memory,
            json!({
                "hook_event_name": "PreToolUse", "session_id": SESSION_ID, "tool_name": tool_name,
                "tool_use_id": format!("toolu_{tool_name}"), "tool_input": tool_input
            }),
        )
        .into_iter()
        .filter(|event| event["type"] == "plan.updated")
        .collect()
    };

    assert_eq!(
        plan_tool(
            "mcp__ccd_turn__update_plan",
            json!({ "items": [{ "content": "Build it", "status": "in_progress" }, { "content": "Check it", "status": "pending" }] })
        ),
        [json!({
            "type": "plan.updated", "actorId": "session-464ad7ab",
            "items": [{ "content": "Build it", "status": "in_progress" }, { "content": "Check it", "status": "pending" }]
        })]
    );
    let statuses = |events: Vec<Value>| {
        events[0]["items"]
            .as_array()
            .unwrap()
            .iter()
            .map(|item| item["status"].clone())
            .collect::<Vec<_>>()
    };
    assert_eq!(
        statuses(plan_tool("mcp__ccd_turn__update_plan", json!({ "advance": true }))),
        [json!("completed"), json!("in_progress")]
    );
    assert_eq!(
        statuses(plan_tool("mcp__ccd_turn__wrap_up", json!({}))),
        [json!("completed"), json!("completed")]
    );
    assert_eq!(plan_tool("Bash", json!({})), Vec::<Value>::new());
    let next_prompt = events(
        &desks,
        &mut memory,
        json!({ "hook_event_name": "UserPromptSubmit", "session_id": SESSION_ID, "prompt": "Next" }),
    );
    assert!(next_prompt.contains(&json!({ "type": "plan.updated", "actorId": "session-464ad7ab", "items": [] })));
}

#[test]
fn clears_the_desk_of_a_session_that_ended_and_seats_it_again_when_it_is_resumed() {
    let desks = TestDesks::new(&[]);
    let mut memory = ActivityMemory::default();
    let prompt = json!({ "hook_event_name": "UserPromptSubmit", "session_id": SESSION_ID, "prompt": "Go on" });
    let end = json!({ "hook_event_name": "SessionEnd", "session_id": SESSION_ID });
    events(&desks, &mut memory, prompt.clone());

    let ended = events(&desks, &mut memory, end.clone());

    assert_eq!(types(&ended), ["occupant.left"]);
    assert_eq!(ended[0]["actorId"], "session-464ad7ab");
    assert!(events(&desks, &mut memory, end).is_empty());
    assert_eq!(types(&events(&desks, &mut memory, prompt))[0], "occupant.arrived");
}
