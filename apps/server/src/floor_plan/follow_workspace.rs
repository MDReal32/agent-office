use std::sync::Arc;

use super::constants::WORKSPACE_LOOK_INTERVAL;
use super::floor_plan_loader_service::FloorPlanLoaderService;

/// Keeps the floor plan as the workspace's files have it. What can't be read is told once, and the office
/// goes on with what it shows.
pub async fn follow_workspace(loader: Arc<FloorPlanLoaderService>) {
    let mut trouble = None;
    loop {
        tokio::time::sleep(WORKSPACE_LOOK_INTERVAL).await;
        let problem = loader.follow().err().map(|error| error.message);
        if let Some(reason) = problem.as_ref().filter(|_| problem != trouble) {
            tracing::warn!(reason, "the workspace's rooms and agents can't be read");
        }
        trouble = problem;
    }
}
