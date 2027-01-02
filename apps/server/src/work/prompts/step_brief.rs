use crate::roster::roster_agent::RosterAgent;
use crate::work::talk::question::Question;
use crate::work::tasks::feature::Feature;
use crate::work::tasks::work_task::WorkTask;
use crate::workspace::project_config::ProjectConfig;

/// All that a step's prompt is written from.
#[derive(Debug)]
pub struct StepBrief<'a> {
    pub task: &'a WorkTask,
    pub feature: &'a Feature,
    pub config: &'a ProjectConfig,
    /// The first of the ports that are the step's own.
    pub first_port: u16,
    pub project: &'a str,
    /// Who the coordinator can give the tasks to, each with what it is for.
    pub roles: &'a [RosterAgent],
    /// The project's rules files that load with every request, for the agent that learns the project.
    pub unscoped_rules: &'a [String],
    /// The list of the pages of the code with their warnings, for a plan, build, fix or review step of a
    /// project that has pages.
    pub code_pages: Option<&'a str>,
    /// The project brain's text.
    pub brain: &'a str,
    /// The workspace's company brief, for the coordinator.
    pub company_brief: Option<&'a str>,
    pub owner_language: &'a str,
    /// Files in which the base branch conflicts with the integration branch.
    pub conflicts: &'a [String],
    /// What was said in the feature's thread, as far as this agent may read it.
    pub thread: Option<&'a str>,
    /// The agent's own question that is still open.
    pub question: Option<&'a Question>,
    /// What the runs before this one left.
    pub history: Option<&'a str>,
}
