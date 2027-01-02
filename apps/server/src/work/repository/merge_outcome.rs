#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MergeOutcome {
    /// The integration branch's new head.
    Merged(String),
    Conflict(Vec<String>),
}
