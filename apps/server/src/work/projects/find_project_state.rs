use super::project_state::ProjectState;
use crate::work::tasks::task_state::TaskState;
use crate::work::tasks::work_task::WorkTask;

/// How a project with these tasks stands. An agent that still finishes its step counts before a hold.
pub fn find_project_state(tasks: &[&WorkTask], is_paused: bool, may_start: bool) -> ProjectState {
    if tasks.iter().any(|task| task.state == TaskState::Running) {
        return ProjectState::Working;
    }
    if is_paused {
        return ProjectState::Paused;
    }
    if tasks.iter().any(|task| !task.state.is_over()) {
        return if may_start {
            ProjectState::Queued
        } else {
            ProjectState::WaitingForLimit
        };
    }
    if tasks.iter().any(|task| task.state == TaskState::Parked) {
        return ProjectState::Blocked;
    }

    ProjectState::Idle
}

#[cfg(test)]
mod tests {
    use super::find_project_state;
    use crate::work::projects::project_state::ProjectState;
    use crate::work::tasks::task_kind::TaskKind;
    use crate::work::tasks::task_state::TaskState;
    use crate::work::tasks::work_task::WorkTask;

    fn state_of(states: &[TaskState], is_paused: bool, may_start: bool) -> ProjectState {
        let tasks: Vec<WorkTask> = states
            .iter()
            .map(|&state| WorkTask {
                state,
                ..WorkTask::new(1, "shop", TaskKind::Build, "Show the list")
            })
            .collect();

        find_project_state(&tasks.iter().collect::<Vec<_>>(), is_paused, may_start)
    }

    #[test]
    fn says_what_a_project_waits_for() {
        let (running, waiting, parked, done) = (
            TaskState::Running,
            TaskState::Waiting,
            TaskState::Parked,
            TaskState::Done,
        );

        assert_eq!(state_of(&[parked, running], true, false), ProjectState::Working);
        assert_eq!(state_of(&[waiting], true, true), ProjectState::Paused);
        assert_eq!(state_of(&[waiting], false, false), ProjectState::WaitingForLimit);
        assert_eq!(state_of(&[parked, waiting], false, true), ProjectState::Queued);
        assert_eq!(state_of(&[parked, done], false, false), ProjectState::Blocked);
        assert_eq!(state_of(&[done], false, true), ProjectState::Idle);
        assert_eq!(state_of(&[], false, true), ProjectState::Idle);
    }
}
