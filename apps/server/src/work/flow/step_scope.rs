use std::path::Path;

use serde::de::DeserializeOwned;
use serde_json::Value;

use super::constants::REPORT_UNREADABLE;
use super::step_error::StepError;
use super::work_tools::WorkTools;
use crate::work::repository::project_repository::ProjectRepository;
use crate::work::talk::speaker::Speaker;
use crate::work::tasks::feature::Feature;
use crate::work::tasks::work_task::WorkTask;

/// A finished step whose answer the office acts on.
#[derive(Debug)]
pub struct StepScope<'a> {
    pub tools: &'a WorkTools,
    pub repository: &'a ProjectRepository,
    pub feature: &'a Feature,
    pub task: &'a WorkTask,
    pub clone: &'a Path,
    pub report: &'a Value,
}

impl StepScope<'_> {
    pub fn read_report<T: DeserializeOwned>(&self) -> Result<T, StepError> {
        serde_json::from_value(self.report.clone())
            .map_err(|error| StepError::Agent(vec![format!("{REPORT_UNREADABLE} It says: {error}.")]))
    }

    /// Tells in the feature's thread how this step went.
    pub fn report_to_thread(&self, text: &str) {
        self.tools
            .talk
            .report(self.feature.id, Speaker::of(self.task.phase), text);
    }

    pub fn change_feature(&self, change: impl FnOnce(&mut Feature)) -> Result<(), StepError> {
        self.tools.store.change_feature(self.feature.id, change)?;

        Ok(())
    }
}
