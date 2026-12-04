use super::mapping_context::MappingContext;
use super::to_work_usage::to_work_usage;
use crate::claude::messages::task_progress::TaskProgress;
use crate::events::office_event::OfficeEvent;

pub fn map_task_progress(message: &TaskProgress, context: &MappingContext) -> Vec<OfficeEvent> {
    let Some(actor_id) = context.tasks.occupant_of_task(&message.task_id) else {
        return Vec::new();
    };

    vec![OfficeEvent::WorkProgressed {
        actor_id,
        task_id: message.task_id.clone(),
        summary: message.summary.clone(),
        tool: message.last_tool_name.clone(),
        usage: to_work_usage(message.usage),
    }]
}
