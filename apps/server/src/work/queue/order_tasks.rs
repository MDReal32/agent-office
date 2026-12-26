use std::cmp::Reverse;
use std::collections::HashMap;

use crate::work::tasks::feature::Feature;
use crate::work::tasks::feature_state::FeatureState;
use crate::work::tasks::task_phase::TaskPhase;
use crate::work::tasks::task_state::TaskState;
use crate::work::tasks::work_task::WorkTask;

/// The tasks a step can start for now, the first to start first: half-done ones, nearest to their end
/// first, then fixes from a review or a test, then new ones. The owner's priority decides inside each.
pub fn order_tasks(tasks: &[WorkTask], features: &[Feature], now: i64) -> Vec<WorkTask> {
    let states: HashMap<i64, TaskState> = tasks.iter().map(|task| (task.id, task.state)).collect();
    let active: Vec<i64> = features
        .iter()
        .filter(|feature| feature.state == FeatureState::Active)
        .map(|feature| feature.id)
        .collect();
    let mut startable: Vec<WorkTask> = tasks
        .iter()
        .filter(|task| matches!(task.state, TaskState::Waiting | TaskState::Interrupted))
        .filter(|task| active.contains(&task.feature_id))
        .filter(|task| task.waits_until.is_none_or(|until| until <= now))
        .filter(|task| task.waits_for_question.is_none())
        .filter(|task| {
            task.depends_on
                .iter()
                .all(|id| states.get(id) == Some(&TaskState::Done))
        })
        .cloned()
        .collect();
    startable.sort_by_key(|task| (rank(task), Reverse(task.priority), task.phase.steps_left(), task.id));

    startable
}

fn rank(task: &WorkTask) -> u8 {
    if task.state == TaskState::Interrupted || task.phase == TaskPhase::Review || task.phase.is_test() {
        return 0;
    }
    if task.is_bug || task.phase == TaskPhase::Fix {
        return 1;
    }

    2
}

#[cfg(test)]
mod tests {
    use super::order_tasks;
    use crate::work::tasks::feature::Feature;
    use crate::work::tasks::feature_state::FeatureState;
    use crate::work::tasks::task_kind::TaskKind;
    use crate::work::tasks::task_phase::TaskPhase;
    use crate::work::tasks::task_state::TaskState;
    use crate::work::tasks::work_task::WorkTask;

    fn feature(state: FeatureState) -> Feature {
        Feature {
            id: 1,
            state,
            ..Feature::new("shop", "a wish list")
        }
    }

    fn task(id: i64, phase: TaskPhase, state: TaskState) -> WorkTask {
        WorkTask {
            id,
            phase,
            state,
            ..WorkTask::new(1, "shop", TaskKind::Build, "a task")
        }
    }

    fn order(tasks: &[WorkTask]) -> Vec<i64> {
        order_tasks(tasks, &[feature(FeatureState::Active)], 100)
            .iter()
            .map(|task| task.id)
            .collect()
    }

    #[test]
    fn takes_half_done_tasks_first_then_fixes_then_new_ones() {
        let bug = WorkTask {
            is_bug: true,
            ..task(3, TaskPhase::Build, TaskState::Waiting)
        };
        let urgent = WorkTask {
            priority: 5,
            ..task(6, TaskPhase::Build, TaskState::Waiting)
        };

        let ordered = order(&[
            task(1, TaskPhase::Build, TaskState::Waiting),
            task(2, TaskPhase::Fix, TaskState::Waiting),
            bug,
            task(4, TaskPhase::Build, TaskState::Interrupted),
            task(5, TaskPhase::Review, TaskState::Waiting),
            urgent,
        ]);

        assert_eq!(ordered, [5, 4, 2, 3, 6, 1]);
    }

    #[test]
    fn leaves_out_what_cannot_start() {
        let waiting = |id| task(id, TaskPhase::Build, TaskState::Waiting);
        let after = |id, depends_on: i64| WorkTask {
            depends_on: vec![depends_on],
            ..waiting(id)
        };
        let later = WorkTask {
            waits_until: Some(101),
            ..waiting(6)
        };
        let asking = WorkTask {
            waits_for_question: Some(1),
            ..waiting(7)
        };

        let ordered = order(&[
            task(1, TaskPhase::Build, TaskState::Done),
            task(2, TaskPhase::Build, TaskState::Parked),
            after(3, 1),
            after(4, 2),
            task(5, TaskPhase::Build, TaskState::Running),
            later,
            asking,
        ]);

        assert_eq!(ordered, [3]);
        assert!(order_tasks(&[waiting(1)], &[feature(FeatureState::Queued)], 100).is_empty());
    }
}
