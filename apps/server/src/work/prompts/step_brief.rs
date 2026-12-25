use crate::work::tasks::feature::Feature;
use crate::work::tasks::work_task::WorkTask;
use crate::workspace::project_config::ProjectConfig;

/// All that a step's prompt is written from.
#[derive(Debug)]
pub struct StepBrief<'a> {
    pub task: &'a WorkTask,
    pub feature: &'a Feature,
    pub config: &'a ProjectConfig,
    pub project: &'a str,
    /// The project brain's text.
    pub brain: &'a str,
    /// The workspace's company brief, for the coordinator.
    pub company_brief: Option<&'a str>,
    pub owner_language: &'a str,
    /// Files in which the base branch conflicts with the integration branch.
    pub conflicts: &'a [String],
}
