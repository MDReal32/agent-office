use std::sync::Arc;

use tokio::time::{Instant, MissedTickBehavior, interval_at};

use super::constants::HIRE_CHECK_INTERVAL;
use super::hiring_service::HiringService;

/// Looks at the hires every `HIRE_CHECK_INTERVAL` for as long as the office runs.
pub async fn check_hires(hiring: Arc<HiringService>) {
    let mut interval = interval_at(Instant::now() + HIRE_CHECK_INTERVAL, HIRE_CHECK_INTERVAL);
    interval.set_missed_tick_behavior(MissedTickBehavior::Delay);
    loop {
        interval.tick().await;
        if let Err(error) = hiring.check_hires().await {
            tracing::warn!(error = error.message, "checking the hires' pull requests failed");
        }
    }
}
