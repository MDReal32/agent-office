use super::constants::USAGE_SHARE_SECONDS;
use super::project_overview::ProjectOverview;
use crate::work::preparation::constants::PROJECT_PREPARATIONS;
use crate::work::preparation::describe_preparation::describe_preparation;
use crate::work::preparation::project_preparations::ProjectPreparations;
use crate::work::projects::find_project_state::find_project_state;
use crate::work::service::work_service::WorkService;
use crate::work::tasks::work_task::WorkTask;

pub fn list_projects(work: &WorkService, tasks: &[WorkTask]) -> rusqlite::Result<Vec<ProjectOverview>> {
    let tools = &work.tools;
    let queues = work.project_queues()?;
    let is_office_paused = work.is_paused()?;
    let allowance = tools.usage.allowance();
    let costs = tools.costs.costs_since(tools.clock.now() - USAGE_SHARE_SECONDS)?;
    let total: f64 = costs.values().sum();

    let current = work.preparations.current();
    let preparations: ProjectPreparations = tools.store.value(PROJECT_PREPARATIONS)?.unwrap_or_default();

    Ok(tools
        .projects()
        .repositories
        .keys()
        .map(|name| {
            let own: Vec<&WorkTask> = tasks.iter().filter(|task| task.project == *name).collect();
            let may_start =
                allowance.may_take_new_jobs() || (allowance.may_start() && own.iter().any(|task| is_going_on(task)));
            let is_paused = is_office_paused || queues.is_paused(name);
            let cost = costs.get(name).copied().unwrap_or_default();

            ProjectOverview {
                name: name.clone(),
                state: find_project_state(&own, is_paused, may_start),
                is_first: queues.first.as_ref() == Some(name),
                preparation: describe_preparation(
                    &preparations.get(name).cloned().unwrap_or_default(),
                    current.as_ref() == Some(name),
                    is_paused,
                    allowance.may_take_new_jobs(),
                ),
                usage_share: (total > 0.0).then(|| cost / total * 100.0),
            }
        })
        .collect())
}

fn is_going_on(task: &WorkTask) -> bool {
    task.is_begun() && !task.state.is_over()
}
