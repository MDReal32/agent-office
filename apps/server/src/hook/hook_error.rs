/// Why an event wasn't reported. Claude Code keeps it in its debug log.
#[derive(Debug, thiserror::Error)]
pub enum HookError {
    #[error("couldn't read the hook's input: {0}")]
    Input(#[from] serde_json::Error),
    #[error("couldn't read the session's transcript: {0}")]
    Transcript(std::io::Error),
    #[error("the office's address is wrong: {0}")]
    Address(&'static str),
    #[error("the plugin gave no key for the office: update the agent-office plugin to the office's version")]
    Key,
    #[error("couldn't reach the office: {0}")]
    Office(#[from] reqwest::Error),
}
