use crate::work::store::work_store_service::WorkStoreService;
use crate::work::tasks::task_kind::TaskKind;
use crate::work::tasks::task_phase::TaskPhase;
use crate::work::tasks::task_state::TaskState;
use crate::work::tasks::work_task::WorkTask;

/// What of a feature is built and what is still to be, so that nothing is handed out twice.
pub fn describe_feature_tasks(store: &WorkStoreService, feature_id: i64) -> rusqlite::Result<String> {
    let lines: Vec<String> = store
        .tasks()?
        .iter()
        .filter(|task| task.feature_id == feature_id && task.kind == TaskKind::Build)
        .map(|task| format!("- {}: {}", task.title, describe_state(task)))
        .collect();

    Ok(lines.join("\n"))
}

fn describe_state(task: &WorkTask) -> &'static str {
    match (task.state, task.phase) {
        (TaskState::Done, _) => "done",
        (TaskState::Parked | TaskState::Cancelled, _) => "given up",
        (_, TaskPhase::Review) => "built, in review, not merged yet",
        (_, TaskPhase::Fix) => "built, sent back by the reviewer, not merged yet",
        (TaskState::Waiting, _) => "not started yet, or waiting to go on",
        (TaskState::Running | TaskState::Interrupted, _) => "being built",
    }
}

#[cfg(test)]
mod tests {
    use super::describe_state;
    use crate::work::tasks::task_kind::TaskKind;
    use crate::work::tasks::task_phase::TaskPhase;
    use crate::work::tasks::task_state::TaskState;
    use crate::work::tasks::work_task::WorkTask;

    #[test]
    fn says_that_work_in_review_is_there_though_nobody_sees_it_merged() {
        let state = |phase, state| {
            describe_state(&WorkTask {
                phase,
                state,
                ..WorkTask::new(1, "shop", TaskKind::Build, "Keep the list")
            })
        };

        assert_eq!(
            state(TaskPhase::Review, TaskState::Running),
            "built, in review, not merged yet"
        );
        assert_eq!(state(TaskPhase::Review, TaskState::Done), "done");
        assert_eq!(state(TaskPhase::Build, TaskState::Running), "being built");
    }
}
