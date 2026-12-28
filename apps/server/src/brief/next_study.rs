/// What the office does next about the studies that were asked for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NextStudy {
    Repository(String),
    /// Studies wait until the plan's usage lets new work start.
    AfterTheLimit,
    Nothing,
}
