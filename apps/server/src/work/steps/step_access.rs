use std::path::PathBuf;

use super::write_scope::WriteScope;

/// What an agent may reach in its step.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StepAccess {
    /// The step's clone, by its canonical path.
    pub clone: PathBuf,
    /// Where its screenshots go, by its canonical path.
    pub evidence: PathBuf,
    pub writes: WriteScope,
    /// The hosts its commands and page reads may reach.
    pub domains: Vec<String>,
    /// The hosts its browser may open.
    pub sites: Vec<String>,
}
