use jiff::Timestamp;

use super::reading_count::ReadingCount;

/// A builder run of a project, with what it took in before its first change.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BuilderRun {
    pub project: String,
    pub started: Timestamp,
    pub count: ReadingCount,
}
