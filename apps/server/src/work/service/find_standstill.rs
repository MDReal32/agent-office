use std::collections::HashSet;

use crate::work::tasks::task_state::TaskState;
use crate::work::tasks::work_task::WorkTask;

/// Why none of a feature's tasks can go on without the owner, or None while one can.
pub fn find_standstill(tasks: &[WorkTask]) -> Option<String> {
    let mut finishable: HashSet<i64> = tasks
        .iter()
        .filter(|task| task.state == TaskState::Done)
        .map(|task| task.id)
        .collect();
    let can_go_on = |task: &WorkTask, finishable: &HashSet<i64>| {
        !task.state.is_over() && task.depends_on.iter().all(|id| finishable.contains(id))
    };
    loop {
        let more: Vec<i64> = tasks
            .iter()
            .filter(|task| !finishable.contains(&task.id) && can_go_on(task, &finishable))
            .map(|task| task.id)
            .collect();
        if more.is_empty() {
            break;
        }
        finishable.extend(more);
    }
    let is_moving = tasks
        .iter()
        .any(|task| !task.state.is_over() && finishable.contains(&task.id));
    if is_moving {
        return None;
    }
    let parked = tasks.iter().find(|task| task.state == TaskState::Parked);

    Some(parked.map_or_else(
        || "none of its tasks can go on".to_owned(),
        |task| {
            format!(
                "“{}”: {}",
                task.title,
                task.reason.as_deref().unwrap_or("it can't go on")
            )
        },
    ))
}

#[cfg(test)]
mod tests {
    use super::find_standstill;
    use crate::work::tasks::task_kind::TaskKind;
    use crate::work::tasks::task_state::TaskState;
    use crate::work::tasks::work_task::WorkTask;

    fn task(id: i64, state: TaskState, depends_on: &[i64]) -> WorkTask {
        WorkTask {
            id,
            state,
            depends_on: depends_on.to_vec(),
            reason: Some("no key".to_owned()),
            ..WorkTask::new(1, "shop", TaskKind::Build, "Pay")
        }
    }

    #[test]
    fn goes_on_beside_a_parked_task_and_stands_still_behind_it() {
        let parked = task(1, TaskState::Parked, &[]);

        assert_eq!(
            find_standstill(&[parked.clone(), task(2, TaskState::Waiting, &[])]),
            None
        );
        let behind = [
            parked,
            task(2, TaskState::Done, &[]),
            task(3, TaskState::Waiting, &[1, 2]),
            task(4, TaskState::Waiting, &[3]),
        ];
        assert_eq!(find_standstill(&behind).unwrap(), "“Pay”: no key");
    }
}
