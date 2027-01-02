use crate::work::projects::project_queues::ProjectQueues;
use crate::work::tasks::work_task::WorkTask;

/// Which of the startable tasks get the free places: always the first of the project that has the
/// fewest agents, so no project's queue holds up another's. Of several such projects the one whose
/// turn it is goes first, which `queues` keeps. A project in `one_by_one` never has more than one agent.
pub fn choose_steps(
    mut startable: Vec<WorkTask>,
    running_projects: &[String],
    one_by_one: &[String],
    queues: &mut ProjectQueues,
    places: usize,
) -> Vec<WorkTask> {
    let mut busy = running_projects.to_vec();
    let mut chosen: Vec<WorkTask> = Vec::new();
    while chosen.len() < places {
        let agents = |task: &WorkTask| busy.iter().filter(|project| **project == task.project).count();
        let Some(index) = startable
            .iter()
            .enumerate()
            .filter(|(_, task)| agents(task) == 0 || !one_by_one.contains(&task.project))
            .min_by_key(|(index, task)| (agents(task), queues.place_of(&task.project), *index))
            .map(|(index, _)| index)
        else {
            break;
        };
        let task = startable.remove(index);
        busy.push(task.project.clone());
        queues.note_turn(&task.project);
        chosen.push(task);
    }

    chosen
}

#[cfg(test)]
mod tests {
    use super::choose_steps;
    use crate::work::projects::project_queues::ProjectQueues;
    use crate::work::tasks::task_kind::TaskKind;
    use crate::work::tasks::work_task::WorkTask;

    #[test]
    fn shares_the_places_between_the_projects() {
        let task = |id, project: &str| WorkTask {
            id,
            ..WorkTask::new(1, project, TaskKind::Build, "a task")
        };
        let startable = vec![task(1, "shop"), task(2, "shop"), task(3, "shop"), task(4, "blog")];

        let choose = |running: &[String], places| -> Vec<i64> {
            choose_steps(startable.clone(), running, &[], &mut ProjectQueues::default(), places)
                .iter()
                .map(|task| task.id)
                .collect()
        };

        assert_eq!(choose(&[], 3), [1, 4, 2]);
        assert_eq!(choose(&["shop".to_owned()], 1), [4]);
        assert_eq!(choose(&[], 0), [0i64; 0]);
        assert_eq!(choose(&[], 9), [1, 4, 2, 3]);

        let one_by_one = ["shop".to_owned()];
        let chosen = choose_steps(startable.clone(), &[], &one_by_one, &mut ProjectQueues::default(), 9);
        assert_eq!(chosen.iter().map(|task| task.id).collect::<Vec<_>>(), [1, 4]);
    }
}
