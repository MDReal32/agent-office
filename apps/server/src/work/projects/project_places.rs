use std::path::PathBuf;
use std::sync::Arc;

use crate::programs::program_runner::ProgramRunner;
use crate::settings::environment::Environment;
use crate::workspace::worktree_mode::WorktreeMode;

/// What the repository of any project is opened with.
#[derive(Debug)]
pub struct ProjectPlaces {
    /// The folder whose office this is: the workspace itself, or the home it is in.
    pub office_root: PathBuf,
    pub workspace_root: Arc<PathBuf>,
    /// Where the office keeps its own copies of the projects.
    pub work_directory: PathBuf,
    pub programs: ProgramRunner,
    pub environment: Arc<Environment>,
    pub worktrees: WorktreeMode,
}
