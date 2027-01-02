use std::path::PathBuf;

use jiff::Timestamp;

/// A transcript Claude Code keeps of a builder's run in one of the office's clones.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BuilderTranscript {
    /// The project whose clone the run was in.
    pub project: String,
    pub file: PathBuf,
    /// When the transcript's first entry was written.
    pub started: Timestamp,
}
