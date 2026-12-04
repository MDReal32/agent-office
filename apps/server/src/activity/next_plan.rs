use super::apply_plan_change::apply_plan_change;
use super::constants::{PLAN_TOOL, TODOS_TOOL, WRAP_UP_TOOL};
use super::plan_change::PlanChange;
use super::tool_used::ToolUsed;
use crate::events::plan_item::PlanItem;
use crate::events::plan_item_status::PlanItemStatus;

/// A session's task list after a tool call, or None when the call changes no list: the plan tool
/// changes it, the todo tool replaces it, and wrapping up checks every step off.
pub fn next_plan(tool: &ToolUsed, current: Option<&[PlanItem]>) -> Option<Vec<PlanItem>> {
    let input = tool.tool_input.clone().unwrap_or_default();
    match tool.tool_name.as_str() {
        PLAN_TOOL => Some(apply_plan_change(
            current.unwrap_or_default(),
            PlanChange {
                items: input.items.as_deref(),
                advance: input.advance.unwrap_or(false),
                done: input.done.as_deref().unwrap_or_default(),
                start: input.start,
            },
        )),
        TODOS_TOOL => input.todos.or_else(|| current.map(<[PlanItem]>::to_vec)),
        WRAP_UP_TOOL => current.map(|items| {
            items
                .iter()
                .map(|item| PlanItem {
                    status: PlanItemStatus::Completed,
                    ..item.clone()
                })
                .collect()
        }),
        _ => None,
    }
}
