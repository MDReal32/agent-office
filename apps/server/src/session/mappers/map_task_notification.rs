use super::mapping_context::MappingContext;
use super::to_work_finished_status::to_work_finished_status;
use super::to_work_usage::to_work_usage;
use crate::claude::messages::task_notification::TaskNotification;
use crate::events::office_event::OfficeEvent;

/// A subagent's task ending. In an agent's own session it names that session, so its report stays
/// out of PM's chat.
pub fn map_task_notification(message: &TaskNotification, context: &MappingContext) -> Vec<OfficeEvent> {
    let Some(actor_id) = context.tasks.occupant_of_task(&message.task_id) else {
        return Vec::new();
    };

    vec![OfficeEvent::WorkFinished {
        actor_id,
        task_id: message.task_id.clone(),
        status: to_work_finished_status(message.status),
        summary: message.summary.clone(),
        usage: message.usage.map(to_work_usage),
        session_id: context
            .lead
            .conversation_id
            .as_ref()
            .map(|_| message.session_id.clone()),
    }]
}
