use super::activity_context::ActivityContext;
use super::next_plan::next_plan;
use super::tool_used::ToolUsed;
use crate::events::office_event::OfficeEvent;

/// A session's task list as its plan tools change it, shown in its conversation like the desktop app
/// shows it under the latest message.
pub fn map_plan_change(tool: &ToolUsed, desk_id: &str, context: &mut ActivityContext) -> Vec<OfficeEvent> {
    if tool.source.agent_id.is_some() {
        return Vec::new();
    }
    let current = context.memory.plans.get(&tool.source.session_id).map(Vec::as_slice);
    let Some(items) = next_plan(tool, current) else {
        return Vec::new();
    };
    context
        .memory
        .plans
        .insert(tool.source.session_id.clone(), items.clone());

    vec![OfficeEvent::PlanUpdated {
        actor_id: desk_id.to_owned(),
        items,
    }]
}
