/// Whose log an agent reads.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LogScope {
    /// The whole one, for the office's own agents.
    Office,
    /// What isn't about another project, for the agents of the project or repository of that name.
    Only(String),
}
