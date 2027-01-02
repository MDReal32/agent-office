use serde::Serialize;

use super::chat_message_event::ChatMessageEvent;
use super::plan_item::PlanItem;
use super::serialize_chat_messages::serialize_chat_messages;
use super::work_finished_status::WorkFinishedStatus;
use super::work_usage::WorkUsage;
use crate::floor_plan::floor_plan::FloorPlan;
use crate::floor_plan::occupant::Occupant;
use crate::roster::agent_proposal::AgentProposal;

/// Everything the page draws, `OfficeEvent` in `@agent-office/api`. Every event that something did
/// names its actor by occupant id, so a person and an agent differ only in their occupant.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "type", rename_all_fields = "camelCase")]
pub enum OfficeEvent {
    #[serde(rename = "occupant.arrived")]
    OccupantArrived { occupant: Occupant },
    /// Someone's desk is gone from the floor plan, as a session's outside the office is once it ended.
    #[serde(rename = "occupant.left")]
    OccupantLeft { actor_id: String },
    /// The whole floor plan again, after the workspace's rooms or agents changed while the office runs.
    #[serde(rename = "floor-plan.changed")]
    FloorPlanChanged { floor_plan: FloorPlan },
    /// A founder opened the office page and sits at their desk, or closed it and left the desk empty.
    #[serde(rename = "presence.changed")]
    PresenceChanged { actor_id: String, present: bool },
    #[serde(rename = "chat.message")]
    ChatMessage(ChatMessageEvent),
    /// The chat as it stood when the office last stopped, sent once when it starts again. Unlike a
    /// `chat.message`, it is history: it starts no one's turn.
    #[serde(rename = "chat.restored")]
    ChatRestored {
        #[serde(serialize_with = "serialize_chat_messages")]
        messages: Vec<ChatMessageEvent>,
    },
    /// The next piece of a chat message while it is being written. The whole message follows as a
    /// `chat.message` from the same actor in the same conversation, which takes the pieces' place.
    #[serde(rename = "chat.delta")]
    ChatDelta {
        actor_id: String,
        text: String,
        conversation_id: Option<String>,
    },
    #[serde(rename = "work.started")]
    WorkStarted {
        actor_id: String,
        task_id: String,
        assignment: String,
    },
    #[serde(rename = "work.tool")]
    WorkTool {
        actor_id: String,
        tool: String,
        /// What it is called with, for people to read, None when nobody knows or there is nothing.
        #[serde(skip_serializing_if = "Option::is_none")]
        detail: Option<String>,
    },
    #[serde(rename = "work.progressed")]
    WorkProgressed {
        actor_id: String,
        task_id: String,
        summary: Option<String>,
        tool: Option<String>,
        usage: WorkUsage,
    },
    /// `session_id` is the Claude Code session outside the office the work was done in, and None for
    /// work in the office's own session, whose reports belong in its chat.
    #[serde(rename = "work.finished")]
    WorkFinished {
        actor_id: String,
        task_id: String,
        status: WorkFinishedStatus,
        summary: String,
        usage: Option<WorkUsage>,
        session_id: Option<String>,
    },
    /// `actor_id` is None when the denied call came from an agent the office could not place.
    #[serde(rename = "permission.denied")]
    PermissionDenied { actor_id: Option<String>, tool: String },
    /// `cost_usd` is the running estimate for the whole session so far, not for this turn alone.
    #[serde(rename = "turn.finished")]
    TurnFinished {
        actor_id: String,
        cost_usd: f64,
        is_error: bool,
    },
    /// PM's session stopped in the middle of its work. The next message to PM starts it again.
    #[serde(rename = "session.ended")]
    SessionEnded { actor_id: String },
    /// Someone's task list as it stands now. An empty list means there is none any more.
    #[serde(rename = "plan.updated")]
    PlanUpdated { actor_id: String, items: Vec<PlanItem> },
    /// An agent of the office proposed an agent for the founders to check and save.
    #[serde(rename = "roster.agent-proposed")]
    AgentProposed { proposal: AgentProposal },
    /// The company brief or the study for it stands differently now, so an open page reads it again.
    #[serde(rename = "brief.changed")]
    BriefChanged,
    /// The repository the owner is asked about came further or is settled, so an open page reads it again.
    #[serde(rename = "connection.changed")]
    ConnectionChanged,
    /// The repository the owner is asked to let go came further or is settled, so an open page reads it again.
    #[serde(rename = "disconnection.changed")]
    DisconnectionChanged,
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::OfficeEvent;
    use crate::events::chat_message_event::ChatMessageEvent;

    #[test]
    fn writes_each_event_as_the_page_reads_it() {
        let message = ChatMessageEvent {
            actor_id: "founder-octocat".to_owned(),
            text: "Hi".to_owned(),
            conversation_id: None,
            image_ids: None,
        };

        assert_eq!(
            serde_json::to_value(OfficeEvent::PresenceChanged {
                actor_id: "founder-octocat".to_owned(),
                present: true
            })
            .unwrap(),
            json!({ "type": "presence.changed", "actorId": "founder-octocat", "present": true })
        );
        assert_eq!(
            serde_json::to_value(OfficeEvent::ChatRestored {
                messages: vec![message]
            })
            .unwrap(),
            json!({
                "type": "chat.restored",
                "messages": [
                    { "type": "chat.message", "actorId": "founder-octocat", "text": "Hi", "conversationId": null }
                ]
            })
        );
        assert_eq!(
            serde_json::to_value(OfficeEvent::DisconnectionChanged).unwrap(),
            json!({ "type": "disconnection.changed" })
        );
    }
}
