use tokio::time::Instant;

use super::plan_limits::PlanLimits;

/// The plan's limits as they were last read, or None when they couldn't be, and when.
#[derive(Debug, Clone)]
pub struct LimitsReading {
    pub limits: Option<PlanLimits>,
    pub read_at: Instant,
}
