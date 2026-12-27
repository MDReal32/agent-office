use serde::Serialize;

use super::idea_overview::IdeaOverview;
use super::list_projects::list_projects;
use super::project_overview::ProjectOverview;
use crate::work::service::work_service::WorkService;
use crate::work::tasks::feature::Feature;
use crate::work::tasks::work_task::WorkTask;
use crate::work::usage::allowance::Allowance;

/// What the office works on by itself, and what the plan's usage allows it.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkOverview {
    pub is_paused: bool,
    pub allowance: Allowance,
    pub five_hour_used: Option<f64>,
    pub weekly_used: Option<f64>,
    pub running: usize,
    pub projects: Vec<ProjectOverview>,
    pub ideas: Vec<IdeaOverview>,
    pub features: Vec<Feature>,
    pub tasks: Vec<WorkTask>,
}

impl WorkOverview {
    pub fn read(work: &WorkService) -> rusqlite::Result<Self> {
        let tasks = work.tools.store.tasks()?;
        let ideas = work.tools.ideas.store.ideas()?;
        let usage = work.tools.usage.usage();

        Ok(Self {
            is_paused: work.is_paused()?,
            allowance: work.tools.usage.allowance(),
            five_hour_used: usage.five_hour.map(|window| window.used),
            weekly_used: usage.weekly.map(|window| window.used),
            running: work.running_count(),
            projects: list_projects(work, &tasks)?,
            ideas: ideas.into_iter().map(IdeaOverview::from).collect(),
            features: work.tools.store.features()?,
            tasks,
        })
    }
}
