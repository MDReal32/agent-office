use std::path::PathBuf;

use crate::roster::roster_room::RosterRoom;

/// What a hire's pull request changes: the new agent's file, at its path in the repository, and the
/// room whose departments `office.yml` gets, None when its department sits in a room already.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HireChange {
    pub agent_path: PathBuf,
    pub agent_file: String,
    pub room: Option<RosterRoom>,
}
