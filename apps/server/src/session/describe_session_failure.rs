use super::session_stage::SessionStage;
use crate::events::office_event::OfficeEvent;
use crate::events::work_finished_status::WorkFinishedStatus;

/// What a session that stopped in the middle of its work leaves on the page: every task its subagents
/// had open has failed, and so has its lead's own work, so nobody is drawn working for ever.
pub fn describe_session_failure(stage: &SessionStage, session_id: Option<&str>) -> Vec<OfficeEvent> {
    let lead = &stage.lead;
    let conversation = lead
        .conversation_id
        .as_ref()
        .map(|agent_id| session_id.unwrap_or(agent_id).to_owned());
    let fail = |actor_id: String, task_id: String| OfficeEvent::WorkFinished {
        actor_id,
        task_id,
        status: WorkFinishedStatus::Failed,
        summary: String::new(),
        usage: None,
        session_id: conversation.clone(),
    };
    let mut events: Vec<OfficeEvent> = stage
        .tasks
        .take_open()
        .into_iter()
        .map(|(task_id, occupant_id)| fail(occupant_id, task_id))
        .collect();
    events.push(match &conversation {
        Some(session_id) => fail(lead.actor_id.clone(), session_id.clone()),
        None => OfficeEvent::SessionEnded {
            actor_id: lead.actor_id.clone(),
        },
    });

    events
}
