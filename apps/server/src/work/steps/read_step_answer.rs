use super::step_ending::StepEnding;
use crate::claude::constants::TURN_SUCCEEDED;
use crate::claude::messages::result_message::ResultMessage;
use crate::work::reports::step_answer::StepAnswer;
use crate::work::reports::step_outcome::StepOutcome;
use crate::work::tasks::step_note::StepNote;

/// What the end of a turn means for its step, with the note its agent left, or None when the agent was told to save during it and
/// the turn that saves is still to come. `trouble` is Claude Code's own word for a turn that Claude
/// itself couldn't answer.
pub fn read_step_answer(
    result: &ResultMessage,
    trouble: Option<String>,
    is_saving: bool,
) -> Option<(StepEnding, Option<StepNote>)> {
    if let Some(trouble) = trouble {
        let words = result.result.clone().unwrap_or_default();
        return Some((StepEnding::Unavailable(format!("{trouble}: {words}")), None));
    }
    let answer = result
        .structured_output
        .clone()
        .and_then(|answer| serde_json::from_value::<StepAnswer>(answer).ok());
    let Some(answer) = answer else {
        if is_saving {
            return None;
        }
        let reason = if result.subtype == TURN_SUCCEEDED {
            "it ended without the answer asked for".to_owned()
        } else {
            format!("its session ended with {}", result.subtype)
        };
        return Some((StepEnding::Failed(reason), None));
    };

    let ending = match answer.outcome {
        StepOutcome::Finished => StepEnding::Finished(answer.report),
        StepOutcome::Saved => StepEnding::Saved,
        StepOutcome::Waiting => StepEnding::Waiting,
        StepOutcome::Stuck => StepEnding::Failed(format!("it got stuck with this still to do: {}", answer.note.next)),
    };

    Some((ending, Some(answer.note)))
}
