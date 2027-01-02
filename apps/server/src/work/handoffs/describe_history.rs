use super::describe_handoff::describe_handoff;
use super::handoff_summary::HandoffSummary;
use super::shorten_repeated::shorten_repeated;
use super::task_history::TaskHistory;

/// What the runs before this one left, for an agent that starts knowing nothing of them but the feedback it gets now.
pub fn describe_history(history: &TaskHistory, feedback_now: &[String]) -> Option<String> {
    if history.is_empty() {
        return None;
    }
    let mut parts = vec![
        "Earlier runs worked on this task, and you go on from where they left it. First compare what they say with `git status`, `git log` and the files: where they differ, git is right. Don't try again what failed, unless its reason is gone.".to_owned(),
    ];
    if !history.summaries.is_empty() {
        parts.push(
            "The oldest runs are summed up. When a summary isn't enough, `read_handoffs` shows what a run itself wrote."
                .to_owned(),
        );
    }
    parts.extend(history.summaries.iter().map(describe_summary));
    parts.extend(
        shorten_repeated(&history.handoffs, feedback_now)
            .iter()
            .enumerate()
            .map(|(index, handoff)| describe_handoff(history.first_open_run() + index, handoff)),
    );

    Some(parts.join("\n\n"))
}

fn describe_summary(summary: &HandoffSummary) -> String {
    let page = &summary.summary;
    let mut lines = vec![
        format!("### Runs {} to {}, summed up", summary.first_run, summary.last_run),
        format!("Done: {}", page.done.trim()),
    ];
    if !page.decisions.is_empty() {
        lines.push(format!("Decided:\n- {}", page.decisions.join("\n- ")));
    }
    let failed: Vec<String> = page
        .failed_attempts
        .iter()
        .map(|failed| format!("- {}: {}", failed.attempt.trim(), failed.why_it_failed.trim()))
        .collect();
    if !failed.is_empty() {
        lines.push(format!("Tried and failed:\n{}", failed.join("\n")));
    }
    lines.push(format!("Still open: {}", page.still_open.trim()));

    lines.join("\n")
}

#[cfg(test)]
mod tests {
    use super::describe_history;
    use crate::work::handoffs::failed_attempt::FailedAttempt;
    use crate::work::handoffs::handoff::Handoff;
    use crate::work::handoffs::handoff_ending::HandoffEnding;
    use crate::work::handoffs::handoff_summary::HandoffSummary;
    use crate::work::handoffs::summary_answer::SummaryAnswer;
    use crate::work::handoffs::task_history::TaskHistory;
    use crate::work::tasks::step_note::StepNote;
    use crate::work::tasks::task_phase::TaskPhase;

    #[test]
    fn says_nothing_before_the_first_run_has_ended() {
        assert_eq!(describe_history(&TaskHistory::default(), &[]), None);
    }

    #[test]
    fn puts_the_summary_before_the_runs_after_it() {
        let history = TaskHistory {
            summaries: vec![HandoffSummary {
                first_run: 1,
                last_run: 10,
                last_handoff_id: 10,
                summary: SummaryAnswer {
                    done: "The list is kept.".to_owned(),
                    decisions: Vec::new(),
                    failed_attempts: vec![FailedAttempt {
                        attempt: "Caching it".to_owned(),
                        why_it_failed: "it went stale".to_owned(),
                    }],
                    still_open: "Showing it.".to_owned(),
                },
            }],
            handoffs: vec![Handoff {
                id: 11,
                phase: TaskPhase::Build,
                ending: HandoffEnding::TimeUp,
                note: StepNote {
                    done: "It is shown.".to_owned(),
                    ..StepNote::default()
                },
                feedback: Vec::new(),
                commit: Some("abc1234".to_owned()),
                written_at: 0,
            }],
        };

        let text = describe_history(&history, &[]).unwrap();

        let summary = text.find("Runs 1 to 10").unwrap();
        let failure = text.find("- Caching it: it went stale").unwrap();
        let last = text.find("### Run 11, building: its time was up").unwrap();
        assert!(summary < failure && failure < last, "{text}");
        assert!(text.contains("All its folder held is in commit abc1234."));
    }
}
