use serde::Serialize;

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
    pub features: Vec<Feature>,
    pub tasks: Vec<WorkTask>,
}

impl WorkOverview {
    pub fn read(work: &WorkService) -> rusqlite::Result<Self> {
        let usage = work.tools.usage.usage();

        Ok(Self {
            is_paused: work.is_paused()?,
            allowance: work.tools.usage.allowance(),
            five_hour_used: usage.five_hour.map(|window| window.used),
            weekly_used: usage.weekly.map(|window| window.used),
            running: work.running_count(),
            features: work.tools.store.features()?,
            tasks: work.tools.store.tasks()?,
        })
    }
}
