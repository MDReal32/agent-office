use super::activity_context::ActivityContext;
use super::hook_activity::HookActivity;
use super::map_prompt_submitted::map_prompt_submitted;
use super::map_session_ended::map_session_ended;
use super::map_subagent_stopped::map_subagent_stopped;
use super::map_tool_used::map_tool_used;
use super::map_turn_ended::map_turn_ended;
use super::map_turn_interrupted::map_turn_interrupted;
use crate::events::office_event::OfficeEvent;
use crate::exceptions::http_exception::HttpException;

/// Turns one hook call from a Claude Code session outside the office into the office events it means.
pub fn to_activity_events(
    activity: &HookActivity,
    context: &mut ActivityContext,
) -> Result<Vec<OfficeEvent>, HttpException> {
    Ok(match activity {
        HookActivity::PromptSubmitted(prompt) => map_prompt_submitted(prompt, context)?,
        HookActivity::ToolUsed(tool) => map_tool_used(tool, context),
        HookActivity::SubagentStopped(stopped) => map_subagent_stopped(stopped, context),
        HookActivity::TurnStopped(turn) => map_turn_ended(
            &turn.source,
            Some(turn.last_assistant_message.as_deref().unwrap_or_default()),
            context,
        ),
        HookActivity::TurnFailed(source) => map_turn_ended(source, None, context),
        HookActivity::TurnInterrupted(source) => map_turn_interrupted(&source.session_id, context.memory),
        HookActivity::SessionEnded(source) => map_session_ended(&source.session_id, context.memory),
    })
}
