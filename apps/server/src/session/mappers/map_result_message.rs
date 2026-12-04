use crate::claude::messages::result_message::ResultMessage;
use crate::events::office_event::OfficeEvent;
use crate::events::work_finished_status::WorkFinishedStatus;
use crate::session::session_lead::SessionLead;

/// The end of a turn. PM's ends PM's turn, with the session's running cost. An agent's own session
/// finishes the agent's work at its desk instead, with the session's id, so its closing text, already
/// said in its conversation, stays out of PM's chat.
pub fn map_result_message(message: &ResultMessage, lead: &SessionLead) -> Vec<OfficeEvent> {
    if lead.conversation_id.is_none() {
        return vec![OfficeEvent::TurnFinished {
            actor_id: lead.actor_id.clone(),
            cost_usd: message.total_cost_usd,
            is_error: message.is_error,
        }];
    }
    let status = if message.is_error {
        WorkFinishedStatus::Failed
    } else {
        WorkFinishedStatus::Completed
    };

    vec![OfficeEvent::WorkFinished {
        actor_id: lead.actor_id.clone(),
        task_id: message.session_id.clone(),
        status,
        summary: message.result.clone().unwrap_or_default(),
        usage: None,
        session_id: Some(message.session_id.clone()),
    }]
}
