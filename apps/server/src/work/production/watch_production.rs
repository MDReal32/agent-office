use std::sync::Arc;

use super::constants::{LINE_CHECK_URL, LOOK_EVERY};
use super::look_at_production::look_at_production;
use crate::work::service::work_service::WorkService;

/// Looks at the projects' products for as long as the office runs, also while the work is paused.
pub async fn watch_production(work: Arc<WorkService>) {
    let has_production = work
        .tools
        .config
        .projects
        .values()
        .any(|project| project.production.is_some());
    if !has_production {
        return;
    }
    loop {
        look_at_production(&work.tools, LINE_CHECK_URL).await;
        tokio::time::sleep(LOOK_EVERY).await;
    }
}
