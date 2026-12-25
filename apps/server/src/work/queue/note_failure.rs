use super::constants::{FAILURE_PAUSE, FAILURES_BEFORE_LAST_TRY};
use crate::work::tasks::task_state::TaskState;
use crate::work::tasks::work_task::WorkTask;

/// Counts a failed step. After the third the task gets one more try by an agent that knows nothing of
/// the others, and when that fails too it is parked, so the rest goes on.
pub fn note_failure(task: &mut WorkTask, reason: &str, now: i64) {
    task.failures += 1;
    task.report = None;
    if task.had_last_try {
        task.state = TaskState::Parked;
        task.reason = Some(format!(
            "it failed {} times, the last time because {reason}",
            task.failures
        ));
        return;
    }
    if task.failures >= FAILURES_BEFORE_LAST_TRY {
        task.had_last_try = true;
        task.session_id = None;
        task.builder_session_id = None;
        task.note = None;
    }
    task.state = TaskState::Waiting;
    task.waits_until = Some(now + FAILURE_PAUSE * i64::from(task.failures));
}

#[cfg(test)]
mod tests {
    use super::note_failure;
    use crate::work::tasks::task_kind::TaskKind;
    use crate::work::tasks::task_state::TaskState;
    use crate::work::tasks::work_task::WorkTask;

    #[test]
    fn gives_a_fresh_agent_the_fourth_try_and_then_parks_the_task() {
        let mut task = WorkTask::new(1, "shop", TaskKind::Build, "a task");
        task.session_id = Some("session-1".to_owned());

        note_failure(&mut task, "the tests fail", 0);
        note_failure(&mut task, "the tests fail", 0);
        assert_eq!((task.state, task.session_id.is_some()), (TaskState::Waiting, true));

        note_failure(&mut task, "the tests fail", 0);
        assert_eq!((task.state, task.session_id.is_some()), (TaskState::Waiting, false));

        note_failure(&mut task, "the tests fail", 0);
        assert_eq!(task.state, TaskState::Parked);
        assert_eq!(
            task.reason.unwrap(),
            "it failed 4 times, the last time because the tests fail"
        );
    }
}
