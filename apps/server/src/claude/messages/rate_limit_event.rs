use serde::Deserialize;
use serde_json::Value;

/// How much of the plan is used, which Claude Code says after an answer. Its form isn't documented,
/// so it is kept as it came, and one in another form never costs the session its other messages.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct RateLimitEvent {
    #[serde(default)]
    pub rate_limit_info: Value,
}

impl RateLimitEvent {
    /// Whether the answer was paid for beyond the plan.
    pub fn is_using_overage(&self) -> bool {
        self.rate_limit_info["isUsingOverage"] == true
    }
}
