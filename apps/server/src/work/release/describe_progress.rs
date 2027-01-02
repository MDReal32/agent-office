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
    let has_to_wait = |task: &WorkTask| {
        own.iter()
            .any(|other| task.depends_on.contains(&other.id) && !other.state.is_over())
    };
    let current = own.iter().filter(|task| !task.state.is_over()).min_by_key(|task| {
        (
            task.state != TaskState::Running,
            has_to_wait(task),
            task.phase.steps_left(),
            task.id,
        )
    });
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

    let when = if current.state == TaskState::Running {
        "now"
    } else {
        "next"
    };

    format!(
        "{done} of {} tasks done, {when} {}: “{}”{bugs}",
        own.len(),
        current.phase.describe(),
        current.title
    )
}

#[cfg(test)]
mod tests {
    use super::describe_progress;
    use crate::work::tasks::feature::Feature;
    use crate::work::tasks::feature_state::FeatureState;
    use crate::work::tasks::task_kind::TaskKind;
    use crate::work::tasks::task_state::TaskState;
    use crate::work::tasks::work_task::WorkTask;

    #[test]
    fn names_the_task_that_can_go_on_and_not_the_one_that_waits_for_it() {
        let feature = Feature {
            id: 1,
            state: FeatureState::Active,
            ..Feature::new("shop", "add a wish list")
        };
        let mut build = WorkTask {
            id: 1,
            state: TaskState::Interrupted,
            ..WorkTask::new(1, "shop", TaskKind::Build, "Keep the list")
        };
        let test = WorkTask {
            id: 2,
            depends_on: vec![1],
            ..WorkTask::new(1, "shop", TaskKind::Test, "Test it")
        };

        let paused = describe_progress(&feature, &[build.clone(), test.clone()]);
        assert_eq!(paused, "0 of 2 tasks done, next building: “Keep the list”");

        build.state = TaskState::Running;
        let running = describe_progress(&feature, &[build, test]);
        assert_eq!(running, "0 of 2 tasks done, now building: “Keep the list”");
    }
}
