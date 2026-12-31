use std::path::PathBuf;

/// Where a step is drawn, and the folder its agent works in.
#[derive(Debug, Clone)]
pub struct StepDesk {
    pub actor_id: String,
    pub root: PathBuf,
}
