use std::path::PathBuf;

/// A program of this machine, who started it, and the folder it works in.
pub struct RunningProgram {
    pub process_id: u32,
    pub parent_id: Option<u32>,
    pub folder: PathBuf,
}
