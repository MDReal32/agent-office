use std::path::PathBuf;
use std::sync::Arc;

use super::session_role::SessionRole;

/// Which folder a session's lead works in and as what. Both may change while the office runs.
#[derive(Debug, Clone, PartialEq)]
pub struct LeadSeat {
    pub root: Arc<PathBuf>,
    pub role: SessionRole,
    /// Where the file of the role's agent lies, when it isn't among the office's own agents.
    pub agents_directory: Option<PathBuf>,
    /// Where the lead worked before, whose conversation it takes along.
    pub earlier_root: Option<Arc<PathBuf>>,
}

impl LeadSeat {
    pub fn new(root: Arc<PathBuf>, role: SessionRole) -> Self {
        Self {
            root,
            role,
            agents_directory: None,
            earlier_root: None,
        }
    }
}
