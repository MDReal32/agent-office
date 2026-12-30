use super::constants::STOPPED_WITHOUT_A_NOTE;
use super::handoff::Handoff;
use crate::work::tasks::step_note::StepNote;

/// The handoffs without what a reader has already: feedback that stands in the run before or that is sent back again
/// now, and the office's own note for a run that was stopped when another run went on from it. A task that is stopped
/// often would else bring the same text once for every time.
pub fn shorten_repeated(handoffs: &[Handoff], feedback_now: &[String]) -> Vec<Handoff> {
    let mut shortened = handoffs.to_vec();
    for (index, handoff) in shortened.iter_mut().enumerate() {
        let is_repeated = index > 0 && handoffs[index - 1].feedback == handoff.feedback;
        if !handoff.feedback.is_empty() && handoff.feedback == feedback_now {
            handoff.feedback = vec!["what is sent back to you now.".to_owned()];
        } else if !handoff.feedback.is_empty() && is_repeated {
            handoff.feedback = vec!["the same as the run before.".to_owned()];
        }
        if index + 1 < handoffs.len() && handoff.note.done == STOPPED_WITHOUT_A_NOTE {
            handoff.note = StepNote::default();
            handoff.commit = None;
        }
    }

    shortened
}

#[cfg(test)]
mod tests {
    use super::shorten_repeated;
    use crate::work::handoffs::constants::STOPPED_WITHOUT_A_NOTE;
    use crate::work::handoffs::handoff::Handoff;
    use crate::work::handoffs::handoff_ending::HandoffEnding;
    use crate::work::tasks::step_note::StepNote;
    use crate::work::tasks::task_phase::TaskPhase;

    fn stopped(feedback: &str) -> Handoff {
        Handoff {
            id: 1,
            phase: TaskPhase::Fix,
            ending: HandoffEnding::Saved,
            note: StepNote {
                done: STOPPED_WITHOUT_A_NOTE.to_owned(),
                ..StepNote::default()
            },
            feedback: vec![feedback.to_owned()],
            commit: Some("abc1234".to_owned()),
            written_at: 0,
        }
    }

    #[test]
    fn says_what_was_sent_back_once_and_where_the_last_stopped_run_was() {
        let shortened = shorten_repeated(
            &[
                stopped("The list is empty."),
                stopped("The list is empty."),
                stopped("No test."),
            ],
            &["No test.".to_owned()],
        );

        let feedback: Vec<String> = shortened.iter().map(|handoff| handoff.feedback.concat()).collect();
        assert_eq!(
            feedback,
            [
                "The list is empty.",
                "the same as the run before.",
                "what is sent back to you now."
            ]
        );
        let commits: Vec<bool> = shortened.iter().map(|handoff| handoff.commit.is_some()).collect();
        assert_eq!(commits, [false, false, true]);
        assert_eq!(shortened[0].note, StepNote::default());
        assert_eq!(shortened[2].note.done, STOPPED_WITHOUT_A_NOTE);
    }
}
