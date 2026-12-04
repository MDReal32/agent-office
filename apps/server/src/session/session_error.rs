use std::path::PathBuf;

#[derive(Debug, thiserror::Error)]
pub enum SessionError {
    #[error("the coordinator's instructions could not be read from {path}: {source}")]
    CoordinatorInstructions {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
}
