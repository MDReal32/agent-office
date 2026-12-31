use serde_json::json;

use super::activity_context::ActivityContext;
use super::constants::{DEFAULT_SUBAGENT, HANDBACK_TOOL, SUBAGENT_TOOLS};
use super::map_plan_change::map_plan_change;
use super::map_said_text::map_said_text;
use super::seat_actor::seat_actor;
use super::tool_used::ToolUsed;
use crate::events::office_event::OfficeEvent;
use crate::events::tool_call::constants::PURPOSE;
use crate::events::tool_call::describe_tool_call::describe_tool_call;
use crate::events::with_arrival::with_arrival;

/// Shows the tool at its user's desk, after what the session said before calling it. Of what it is called
/// with, a session outside the office tells only what it is for. A tool that
/// starts a subagent also sets the subagent to work at its own desk on the prompt it was given, and a
/// subagent's handback is kept as its report.
pub fn map_tool_used(tool: &ToolUsed, context: &mut ActivityContext) -> Vec<OfficeEvent> {
    let seating = seat_actor(&tool.source, context);
    let desk_id = seating.occupant.id.clone();
    let mut done = map_said_text(tool, &desk_id, context);
    done.push(OfficeEvent::WorkTool {
        actor_id: desk_id.clone(),
        tool: tool.tool_name.clone(),
        detail: tool
            .tool_input
            .as_ref()
            .and_then(|input| describe_tool_call(&json!({ PURPOSE: input.description }), None)),
    });
    done.extend(map_plan_change(tool, &desk_id, context));
    let mut events = with_arrival(seating, done);
    let input = tool.tool_input.clone().unwrap_or_default();
    if let (HANDBACK_TOOL, Some(agent_id), Some(message)) =
        (tool.tool_name.as_str(), &tool.source.agent_id, &input.message)
        && !message.is_empty()
    {
        context.memory.handbacks.insert(agent_id.clone(), message.clone());
    }
    if !SUBAGENT_TOOLS.contains(&tool.tool_name.as_str()) {
        return events;
    }
    let subagent_type = input.subagent_type.filter(|subagent_type| !subagent_type.is_empty());
    let subagent = (context.seat_agent)(subagent_type.as_deref().unwrap_or(DEFAULT_SUBAGENT));
    let started = OfficeEvent::WorkStarted {
        actor_id: subagent.occupant.id.clone(),
        task_id: tool.tool_use_id.clone(),
        assignment: input.prompt.or(input.description).unwrap_or_default(),
    };
    events.extend(with_arrival(subagent, vec![started]));

    events
}
