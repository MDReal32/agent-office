use super::constants::USAGE_SHARE_SECONDS;
use super::project_overview::ProjectOverview;
use crate::work::projects::find_project_state::find_project_state;
use crate::work::service::work_service::WorkService;
use crate::work::tasks::work_task::WorkTask;

pub fn list_projects(work: &WorkService, tasks: &[WorkTask]) -> rusqlite::Result<Vec<ProjectOverview>> {
    let tools = &work.tools;
    let queues = work.project_queues()?;
    let is_office_paused = work.is_paused()?;
    let may_start = tools.usage.allowance().may_start();
    let costs = tools.costs.costs_since(tools.clock.now() - USAGE_SHARE_SECONDS)?;
    let total: f64 = costs.values().sum();

    Ok(tools
        .projects()
        .repositories
        .keys()
        .map(|name| {
            let own: Vec<&WorkTask> = tasks.iter().filter(|task| task.project == *name).collect();
            let cost = costs.get(name).copied().unwrap_or_default();

            ProjectOverview {
                name: name.clone(),
                state: find_project_state(&own, is_office_paused || queues.is_paused(name), may_start),
                is_first: queues.first.as_ref() == Some(name),
                usage_share: (total > 0.0).then(|| cost / total * 100.0),
            }
        })
        .collect())
}
