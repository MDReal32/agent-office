use super::add_new::add_new;
use super::constants::{OFFICE_FAILURE_PAUSE, OFFICE_FAILURE_PAUSE_LIMIT, OFFICE_TRIES};
use super::step_error::StepError;
use crate::work::queue::note_failure::note_failure;
use crate::work::repository::repository_error::RepositoryError;
use crate::work::tasks::task_state::TaskState;
use crate::work::tasks::work_task::WorkTask;

/// What becomes of a task whose step didn't get it on: the agent tries again with what to put right,
/// the office tries its own part again later, or the owner is needed.
pub fn settle_error(task: &mut WorkTask, error: StepError, now: i64) {
    let reason = error.to_string();
    match error {
        StepError::Agent(problems) => {
            add_new(&mut task.feedback, problems);
            note_failure(task, &reason, now);
        }
        StepError::Blocked(_) | StepError::Repository(RepositoryError::Setup(_) | RepositoryError::Refused(_)) => {
            park(task, reason);
        }
        StepError::Repository(_) | StepError::Store(_) | StepError::Unavailable(_) => {
            task.office_failures += 1;
            if task.office_failures >= OFFICE_TRIES {
                park(task, format!("the office tried {OFFICE_TRIES} times: {reason}"));
                return;
            }
            let has_begun = task.session_id.is_some() || task.report.is_some();
            task.state = if has_begun {
                TaskState::Interrupted
            } else {
                TaskState::Waiting
            };
            let doubled = OFFICE_FAILURE_PAUSE.saturating_mul(1 << (task.office_failures - 1).min(16));
            task.waits_until = Some(now + doubled.min(OFFICE_FAILURE_PAUSE_LIMIT));
        }
    }
}

fn park(task: &mut WorkTask, reason: String) {
    task.state = TaskState::Parked;
    task.reason = Some(reason);
}

#[cfg(test)]
mod tests {
    use super::settle_error;
    use crate::work::flow::constants::OFFICE_TRIES;
    use crate::work::flow::step_error::StepError;
    use crate::work::repository::repository_error::RepositoryError;
    use crate::work::tasks::task_kind::TaskKind;
    use crate::work::tasks::task_state::TaskState;
    use crate::work::tasks::work_task::WorkTask;

    fn task() -> WorkTask {
        WorkTask::new(1, "shop", TaskKind::Build, "a task")
    }

    #[test]
    fn tries_the_offices_own_part_again_later_without_counting_it_against_the_agent() {
        let mut task = task();
        task.session_id = Some("session-1".to_owned());

        settle_error(&mut task, StepError::Unavailable("offline".to_owned()), 0);
        assert_eq!((task.state, task.waits_until), (TaskState::Interrupted, Some(300)));
        settle_error(&mut task, StepError::Unavailable("offline".to_owned()), 0);
        assert_eq!((task.waits_until, task.failures), (Some(600), 0));

        for _ in 2..OFFICE_TRIES {
            settle_error(&mut task, StepError::Unavailable("offline".to_owned()), 0);
        }
        assert_eq!(task.state, TaskState::Parked);
    }

    #[test]
    fn parks_at_once_what_only_the_owner_can_put_right() {
        let mut task = task();

        settle_error(&mut task, RepositoryError::Setup("no remote".to_owned()).into(), 0);

        assert_eq!(
            (task.state, task.reason.as_deref()),
            (TaskState::Parked, Some("no remote"))
        );
    }

    #[test]
    fn keeps_what_the_agent_was_told_when_it_is_told_more() {
        let mut task = task();
        task.feedback = vec!["The list is empty.".to_owned()];

        settle_error(&mut task, StepError::Agent(vec!["R1 is broken.".to_owned()]), 0);

        assert_eq!(task.feedback, ["The list is empty.", "R1 is broken."]);
        assert_eq!((task.state, task.failures), (TaskState::Waiting, 1));
    }
}
