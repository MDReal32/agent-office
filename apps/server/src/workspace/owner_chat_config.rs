use serde::Deserialize;

use super::quiet_hours::QuietHours;

/// How the office talks with the owner.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(default, deny_unknown_fields, rename_all = "kebab-case")]
pub struct OwnerChatConfig {
    /// How long the owner must be quiet before the office answers all they wrote at once.
    pub wait_for_more_seconds: i64,
    /// How often what isn't urgent goes out at most, bundled into one message.
    pub news_every_minutes: i64,
    pub quiet_hours: QuietHours,
}

impl Default for OwnerChatConfig {
    fn default() -> Self {
        Self {
            wait_for_more_seconds: 10,
            news_every_minutes: 60,
            quiet_hours: QuietHours::default(),
        }
    }
}
