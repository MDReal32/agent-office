use crate::work::tasks::feature::Feature;
use crate::work::tasks::feature_state::FeatureState;
use crate::work::tasks::task_state::TaskState;
use crate::work::tasks::work_task::WorkTask;

/// How far a feature is, in half a sentence.
pub fn describe_progress(feature: &Feature, tasks: &[WorkTask]) -> String {
    let reason = || feature.reason.clone().unwrap_or_else(|| "it can't go on".to_owned());
    match feature.state {
        FeatureState::Queued => return "waits for its turn".to_owned(),
        FeatureState::Parked => return format!("parked: {}", reason()),
        FeatureState::Passed | FeatureState::Released => return "ready to release".to_owned(),
        FeatureState::Shipped => return "released".to_owned(),
        FeatureState::Cancelled => return "cancelled".to_owned(),
        FeatureState::Active => {}
    }
    let own: Vec<&WorkTask> = tasks.iter().filter(|task| task.feature_id == feature.id).collect();
    let current = own
        .iter()
        .filter(|task| !task.state.is_over())
        .min_by_key(|task| (task.state != TaskState::Running, task.phase.steps_left(), task.id));
    let Some(current) = current else {
        return "about to start".to_owned();
    };
    let done = own.iter().filter(|task| task.state == TaskState::Done).count();
    let bugs = feature
        .tests
        .last()
        .filter(|test| !test.passed)
        .map(|test| format!("; the last test found: {}", test.bugs.join("; ")))
        .unwrap_or_default();

    format!(
        "{done} of {} tasks done, now {}: “{}”{bugs}",
        own.len(),
        current.phase.describe(),
        current.title
    )
}
