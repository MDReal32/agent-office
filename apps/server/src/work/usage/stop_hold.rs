use serde::Deserialize;

const DAY: i64 = 24 * 60 * 60;

/// How long a stop the owner chose holds before the usual one counts again.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum StopHold {
    Day,
    Week,
    /// 30 days.
    Month,
    Always,
}

impl StopHold {
    /// When it ends, None when it doesn't.
    pub fn ends_at(self, now: i64) -> Option<i64> {
        match self {
            Self::Day => Some(now + DAY),
            Self::Week => Some(now + 7 * DAY),
            Self::Month => Some(now + 30 * DAY),
            Self::Always => None,
        }
    }
}
