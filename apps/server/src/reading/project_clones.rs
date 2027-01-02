/// A project under the office's work folder, with the start of the name every Claude Code folder of its
/// clones has, the shared one's and each step's.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProjectClones {
    pub project: String,
    pub session_folder_start: String,
}
