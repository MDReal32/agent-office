use super::activity_context::ActivityContext;
use super::subagent_stopped::SubagentStopped;
use crate::events::office_event::OfficeEvent;
use crate::events::with_arrival::with_arrival;
use crate::events::work_finished_status::WorkFinishedStatus;

/// A subagent's report is its handback when it gave one, else its closing text. Claude Code's own
/// internal agents, such as prompt suggestions, stop with no agent type and are not shown.
pub fn map_subagent_stopped(stopped: &SubagentStopped, context: &mut ActivityContext) -> Vec<OfficeEvent> {
    if stopped.agent_type.is_empty() {
        return Vec::new();
    }
    let report = context
        .memory
        .handbacks
        .remove(&stopped.agent_id)
        .or_else(|| stopped.last_assistant_message.clone())
        .unwrap_or_default();
    let seating = (context.seat_agent)(&stopped.agent_type);
    let finished = OfficeEvent::WorkFinished {
        actor_id: seating.occupant.id.clone(),
        task_id: stopped.agent_id.clone(),
        status: WorkFinishedStatus::Completed,
        summary: report,
        usage: None,
        session_id: Some(stopped.session_id.clone()),
    };

    with_arrival(seating, vec![finished])
}
