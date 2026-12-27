use crate::work::store::work_store_service::WorkStoreService;
use crate::work::tasks::task_kind::TaskKind;
use crate::work::tasks::task_state::TaskState;

/// What of a feature is built and what is still to be, so that nothing is handed out twice.
pub fn describe_feature_tasks(store: &WorkStoreService, feature_id: i64) -> rusqlite::Result<String> {
    let lines: Vec<String> = store
        .tasks()?
        .iter()
        .filter(|task| task.feature_id == feature_id && task.kind == TaskKind::Build)
        .map(|task| {
            let state = match task.state {
                TaskState::Done => "done",
                TaskState::Parked | TaskState::Cancelled => "given up",
                TaskState::Waiting | TaskState::Running | TaskState::Interrupted => "still to be finished",
            };
            format!("- {}: {state}", task.title)
        })
        .collect();

    Ok(lines.join("\n"))
}
