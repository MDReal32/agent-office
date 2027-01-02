/// Why the office has no Claude Code to run its agents with.
#[derive(Debug, thiserror::Error)]
pub enum ClaudeDownloadError {
    #[error("Claude Code isn't made for this machine ({0})")]
    UnknownPlatform(String),
    #[error("Claude Code couldn't be downloaded: {0}")]
    Request(#[from] reqwest::Error),
    #[error("Claude Code couldn't be saved: {0}")]
    Save(#[from] std::io::Error),
    #[error("the downloaded Claude Code isn't the released one: its SHA-256 is {found} instead of {expected}")]
    WrongChecksum { expected: String, found: String },
    #[error("couldn't find your home folder, where the office keeps Claude Code")]
    NoHome,
}
