use serde::{Deserialize, Serialize};

/// From how many percent of a window the office starts nothing new, as the owner chose it, and until
/// when that holds, None for as long as they don't change it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChosenStop {
    pub stop_at: u8,
    pub until: Option<i64>,
}

impl ChosenStop {
    pub fn holds(&self, now: i64) -> bool {
        self.until.is_none_or(|until| now < until)
    }
}
