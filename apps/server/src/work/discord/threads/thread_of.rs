/// What the office knows of a feature's thread.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ThreadOf {
    Open(String),
    /// It gets none: the owner deleted it or its message, or the feature was over before Discord was
    /// there, or its project has no channel.
    Never,
    /// Its message isn't in the project's channel yet.
    Later,
}
