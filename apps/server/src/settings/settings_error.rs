#[derive(Debug, thiserror::Error)]
pub enum SettingsError {
    #[error("The office's settings are invalid:\n{0}\nRun `agent-office setup` to fix them.")]
    Invalid(String),
    #[error("couldn't read or save the office's settings: {0}")]
    Sqlite(#[from] rusqlite::Error),
}
