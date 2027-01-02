use super::map_assistant_message::map_assistant_message;
use super::map_result_message::map_result_message;
use super::map_stream_event::map_stream_event;
use super::map_task_notification::map_task_notification;
use super::map_task_progress::map_task_progress;
use super::map_task_started::map_task_started;
use super::mapping_context::MappingContext;
use crate::claude::messages::claude_message::ClaudeMessage;
use crate::claude::messages::system_message::SystemMessage;
use crate::events::office_event::OfficeEvent;

/// Turns one message into the office events it means. Messages the office does not draw yet, such
/// as hook progress or rate-limit notices, become none.
pub fn to_office_events(message: &ClaudeMessage, context: &MappingContext) -> Vec<OfficeEvent> {
    match message {
        ClaudeMessage::Assistant(assistant) => map_assistant_message(assistant, context),
        ClaudeMessage::StreamEvent(stream_event) => map_stream_event(stream_event, context.lead),
        ClaudeMessage::Result(result) => map_result_message(result, context.lead),
        ClaudeMessage::System(SystemMessage::TaskStarted(started)) => map_task_started(started, context),
        ClaudeMessage::System(SystemMessage::TaskProgress(progress)) => map_task_progress(progress, context),
        ClaudeMessage::System(SystemMessage::TaskNotification(notification)) => {
            map_task_notification(notification, context)
        }
        ClaudeMessage::System(SystemMessage::BackgroundTasksChanged(_) | SystemMessage::Other)
        | ClaudeMessage::RateLimitEvent(_)
        | ClaudeMessage::Other => Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::to_office_events;
    use crate::claude::messages::claude_message::ClaudeMessage;
    use crate::floor_plan::occupant::Occupant;
    use crate::floor_plan::occupant_kind::OccupantKind;
    use crate::floor_plan::seating::Seating;
    use crate::session::mappers::mapping_context::MappingContext;
    use crate::session::session_lead::SessionLead;
    use crate::session::task_registry::TaskRegistry;

    fn seat_agent(agent_name: &str) -> Seating {
        Seating {
            occupant: Occupant {
                id: agent_name.to_owned(),
                kind: OccupantKind::Agent,
                room_id: "management".to_owned(),
                department: Some("ba".to_owned()),
                person: None,
                hiring: None,
                coordination: None,
                repository: None,
            },
            arrived: agent_name == "explorer",
            made_room: None,
        }
    }

    fn map(message: Value, lead: &SessionLead, tasks: &TaskRegistry) -> Value {
        let context = MappingContext {
            lead,
            tasks,
            seat_agent: &seat_agent,
        };
        let message: ClaudeMessage = serde_json::from_value(message).unwrap();

        serde_json::to_value(to_office_events(&message, &context)).unwrap()
    }

    #[test]
    fn follows_a_subagent_from_its_task_start_through_its_tools_to_its_report() {
        let lead = SessionLead {
            actor_id: "pm-coordinator".to_owned(),
            conversation_id: None,
        };
        let tasks = TaskRegistry::default();
        let usage = json!({ "total_tokens": 1200, "tool_uses": 3, "duration_ms": 4000 });

        assert_eq!(
            map(
                json!({ "type": "system", "subtype": "task_started", "task_id": "task-1", "tool_use_id": "toolu-1",
                        "description": "Read the backlog", "subagent_type": "explorer", "session_id": "s" }),
                &lead,
                &tasks
            ),
            json!([
                { "type": "occupant.arrived", "occupant": { "id": "explorer", "kind": "agent", "roomId": "management", "department": "ba", "person": null } },
                { "type": "work.started", "actorId": "explorer", "taskId": "task-1", "assignment": "Read the backlog" }
            ])
        );
        assert_eq!(
            map(
                json!({ "type": "assistant", "parent_tool_use_id": "toolu-1", "session_id": "s",
                        "message": { "content": [{ "type": "text", "text": "notes" }, { "type": "tool_use", "id": "t", "name": "Grep", "input": { "pattern": "cart" } }] } }),
                &lead,
                &tasks
            ),
            json!([{ "type": "work.tool", "actorId": "explorer", "tool": "Grep", "detail": "cart" }])
        );
        assert_eq!(
            map(
                json!({ "type": "system", "subtype": "task_progress", "task_id": "task-1", "description": "d",
                        "usage": usage, "last_tool_name": "Grep", "session_id": "s" }),
                &lead,
                &tasks
            ),
            json!([{ "type": "work.progressed", "actorId": "explorer", "taskId": "task-1", "summary": null, "tool": "Grep",
                     "usage": { "totalTokens": 1200, "toolUses": 3, "durationMs": 4000 } }])
        );
        assert_eq!(
            map(
                json!({ "type": "system", "subtype": "task_notification", "task_id": "task-1", "status": "completed",
                        "output_file": "/tmp/out", "summary": "Three stories.", "session_id": "s" }),
                &lead,
                &tasks
            ),
            json!([{ "type": "work.finished", "actorId": "explorer", "taskId": "task-1", "status": "completed",
                     "summary": "Three stories.", "usage": null, "sessionId": null }])
        );
    }

    #[test]
    fn draws_nothing_for_an_ambient_task_an_unknown_subagent_or_a_message_it_does_not_draw() {
        let lead = SessionLead {
            actor_id: "pm-coordinator".to_owned(),
            conversation_id: None,
        };
        let tasks = TaskRegistry::default();
        let nothing = json!([]);

        assert_eq!(
            map(
                json!({ "type": "system", "subtype": "task_started", "task_id": "t", "description": "d",
                        "subagent_type": "explorer", "ambient": true, "session_id": "s" }),
                &lead,
                &tasks
            ),
            nothing
        );
        assert_eq!(
            map(
                json!({ "type": "assistant", "parent_tool_use_id": "unknown", "session_id": "s",
                        "message": { "content": [{ "type": "tool_use", "id": "t", "name": "Grep", "input": {} }] } }),
                &lead,
                &tasks
            ),
            nothing
        );
        assert_eq!(
            map(
                json!({ "type": "rate_limit_event", "rate_limit_info": {} }),
                &lead,
                &tasks
            ),
            nothing
        );
        assert_eq!(
            map(
                json!({ "type": "system", "subtype": "init", "session_id": "s" }),
                &lead,
                &tasks
            ),
            nothing
        );
    }
}
