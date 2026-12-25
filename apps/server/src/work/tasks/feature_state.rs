use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum FeatureState {
    Queued,
    Active,
    /// It passed every test and waits for the release pull request.
    Passed,
    /// It is in a release pull request the owner can merge.
    Released,
    /// The owner merged it.
    Shipped,
    Parked,
    Cancelled,
}

impl FeatureState {
    /// Whether there is still something to do for it.
    pub fn is_unfinished(self) -> bool {
        matches!(self, Self::Queued | Self::Active | Self::Parked)
    }
}
