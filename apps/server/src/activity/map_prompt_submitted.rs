use super::activity_context::ActivityContext;
use super::is_injected_prompt::is_injected_prompt;
use super::prompt_submitted::PromptSubmitted;
use super::seat_actor::seat_actor;
use crate::events::chat_message_event::ChatMessageEvent;
use crate::events::office_event::OfficeEvent;
use crate::events::with_arrival::with_arrival;
use crate::exceptions::http_exception::HttpException;

/// The founder's prompt sets the session to work, is said in the session's own conversation with the
/// images sent with it, and clears the last prompt's task list. It is said from the session's own
/// desk, since a prompt typed outside the office carries no sign-in. A subagent is only set to work by
/// its prompt, so nothing is ever said from an agent's desk that the agent itself didn't say. A prompt
/// Claude Code put in by itself, such as a subagent's report, is none of these, so it shows nothing.
pub fn map_prompt_submitted(
    prompt: &PromptSubmitted,
    context: &mut ActivityContext,
) -> Result<Vec<OfficeEvent>, HttpException> {
    if is_injected_prompt(&prompt.prompt) {
        return Ok(Vec::new());
    }
    let seating = seat_actor(&prompt.source, context);
    let desk_id = seating.occupant.id.clone();
    let started = OfficeEvent::WorkStarted {
        actor_id: desk_id.clone(),
        task_id: prompt
            .prompt_id
            .clone()
            .unwrap_or_else(|| prompt.source.session_id.clone()),
        assignment: prompt.prompt.clone(),
    };
    if prompt.source.agent_id.is_some() {
        return Ok(with_arrival(seating, vec![started]));
    }

    context.memory.said.remove(&desk_id);
    let had_plan = context.memory.plans.remove(&prompt.source.session_id).is_some();
    let image_ids = prompt
        .prompt_images
        .iter()
        .flatten()
        .map(|image| (context.save_image)(image))
        .collect::<Result<Vec<_>, _>>()?;
    let mut events = vec![
        OfficeEvent::ChatMessage(ChatMessageEvent {
            actor_id: desk_id.clone(),
            text: prompt.prompt.clone(),
            conversation_id: Some(desk_id.clone()),
            image_ids: (!image_ids.is_empty()).then_some(image_ids),
        }),
        started,
    ];
    if had_plan {
        events.push(OfficeEvent::PlanUpdated {
            actor_id: desk_id,
            items: Vec::new(),
        });
    }

    Ok(with_arrival(seating, events))
}
