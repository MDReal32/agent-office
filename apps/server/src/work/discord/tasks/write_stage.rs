use super::constants::REASON_LENGTH;
use crate::work::tasks::feature::Feature;
use crate::work::tasks::feature_state::FeatureState;
use crate::work::tasks::task_kind::TaskKind;
use crate::work::tasks::task_state::TaskState;
use crate::work::tasks::work_task::WorkTask;
use crate::work::text::shorten::shorten;

/// Where a task is and what still comes before the owner can have it, on one line.
pub fn write_stage(feature: &Feature, tasks: &[WorkTask]) -> String {
    match feature.state {
        FeatureState::Queued => "○ Waits for its turn".to_owned(),
        FeatureState::Active => write_way_left(feature, tasks).to_owned(),
        FeatureState::Passed => "✅ Done, it comes with the next release".to_owned(),
        FeatureState::Released => "✅ Ready for you".to_owned(),
        FeatureState::Shipped => "✅ Released".to_owned(),
        FeatureState::Parked => {
            let reason = feature.reason.as_deref().unwrap_or("it can't go on");
            format!("✋ On hold: {}", shorten(reason, REASON_LENGTH))
        }
        FeatureState::Cancelled => "✖️ Cancelled".to_owned(),
    }
}

fn write_way_left(feature: &Feature, tasks: &[WorkTask]) -> &'static str {
    let is_open = |kind: TaskKind| {
        tasks
            .iter()
            .any(|task| task.feature_id == feature.id && task.kind == kind && !task.state.is_over())
    };
    let is_built = tasks
        .iter()
        .any(|task| task.feature_id == feature.id && task.kind == TaskKind::Build && task.state == TaskState::Done);
    if is_open(TaskKind::Build) {
        return "◐ Building → testing → ready for you";
    }
    if is_built {
        return "◐ Testing → ready for you";
    }

    "◐ Planning → building → testing → ready for you"
}

#[cfg(test)]
mod tests {
    use super::write_stage;
    use crate::work::tasks::feature::Feature;
    use crate::work::tasks::feature_state::FeatureState;
    use crate::work::tasks::task_kind::TaskKind;
    use crate::work::tasks::task_state::TaskState;
    use crate::work::tasks::work_task::WorkTask;

    fn active() -> Feature {
        Feature {
            id: 3,
            state: FeatureState::Active,
            ..Feature::new("shop", "add a wish list")
        }
    }

    fn task(kind: TaskKind, state: TaskState) -> WorkTask {
        WorkTask {
            state,
            ..WorkTask::new(3, "shop", kind, "a part")
        }
    }

    #[test]
    fn tells_what_still_comes() {
        let plan = task(TaskKind::Plan, TaskState::Done);
        let test = task(TaskKind::Test, TaskState::Waiting);
        for (tasks, stage) in [
            (vec![], "◐ Planning → building → testing → ready for you"),
            (
                vec![plan.clone(), task(TaskKind::Build, TaskState::Running), test.clone()],
                "◐ Building → testing → ready for you",
            ),
            (
                vec![plan, task(TaskKind::Build, TaskState::Done), test],
                "◐ Testing → ready for you",
            ),
        ] {
            assert_eq!(write_stage(&active(), &tasks), stage);
        }
    }

    #[test]
    fn tells_why_it_is_on_hold() {
        let parked = Feature {
            state: FeatureState::Parked,
            reason: Some("you paused it".to_owned()),
            ..active()
        };

        assert_eq!(write_stage(&parked, &[]), "✋ On hold: you paused it");
    }
}
