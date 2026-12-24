use serde::Deserialize;

use super::usage_limits::UsageLimits;

/// Claude Code's answer to `get_usage`, as far as the office reads it.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct UsageResponse {
    pub rate_limits_available: bool,
    pub rate_limits: Option<UsageLimits>,
}
