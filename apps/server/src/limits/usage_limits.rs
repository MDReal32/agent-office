use serde::Deserialize;

use super::usage_window::UsageWindow;

/// The usage windows the office shows, of those Claude Code reports.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct UsageLimits {
    pub five_hour: Option<UsageWindow>,
    pub seven_day: Option<UsageWindow>,
}
