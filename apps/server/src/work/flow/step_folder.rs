use std::path::PathBuf;

use tokio::sync::OwnedMutexGuard;

/// Where a step works. The shared folder is the step's until this is dropped.
#[derive(Debug)]
pub struct StepFolder {
    pub clone: PathBuf,
    pub hold: Option<OwnedMutexGuard<()>>,
}
