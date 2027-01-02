use crate::work::tasks::task_state::TaskState;
use crate::work::tasks::work_task::WorkTask;

/// Whether a task can't start before the owner sorts out another one, however many lie between them.
pub fn waits_for_parked(task: &WorkTask, tasks: &[&WorkTask]) -> bool {
    let mut seen = vec![task.id];
    let mut needed = task.depends_on.clone();
    while let Some(id) = needed.pop() {
        if seen.contains(&id) {
            continue;
        }
        seen.push(id);
        let Some(other) = tasks.iter().find(|other| other.id == id) else {
            continue;
        };
        if other.state == TaskState::Parked {
            return true;
        }
        if !other.state.is_over() {
            needed.extend(&other.depends_on);
        }
    }

    false
}
