use std::path::PathBuf;

use crate::workspace::office_layout::OfficeLayout;

/// What `agent-office --multirepo` finds where it is run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FolderKind {
    Home(OfficeLayout),
    Empty(PathBuf),
    Repository(PathBuf),
    Other(PathBuf),
}
