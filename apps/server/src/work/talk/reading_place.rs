use std::path::PathBuf;

/// Where a colleague looks before it speaks, and what it finds there.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReadingPlace {
    pub folder: PathBuf,
    /// The task whose work it shows; the project as merged so far without one.
    pub task_title: Option<String>,
}
