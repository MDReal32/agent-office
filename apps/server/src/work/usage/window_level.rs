/// How much of one window is used, from 0 to 100, when it starts again, and when that was read, both
/// in seconds since 1970.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WindowLevel {
    pub used: f64,
    pub resets_at: Option<i64>,
    pub read_at: i64,
}

impl WindowLevel {
    /// When the window starts anew, unless that is over.
    pub fn next_reset(&self, now: i64) -> Option<i64> {
        self.resets_at.filter(|&resets_at| resets_at > now)
    }

    /// Whether it still says something: read lately, of a window that hasn't started again since.
    pub fn is_current(&self, now: i64, max_age: i64) -> bool {
        now - self.read_at <= max_age && self.resets_at.is_none_or(|resets_at| now < resets_at)
    }
}
