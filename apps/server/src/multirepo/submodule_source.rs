/// What the home writes down of a project as its submodule, or why it can't yet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SubmoduleSource {
    Ready { url: String, commit: String },
    NoRemote,
    RelativeRemote,
    NoCommit,
    NothingPushed,
}

impl SubmoduleSource {
    /// Said while a repository moves in.
    pub fn describe(&self) -> &'static str {
        match self {
            Self::Ready { .. } => "Added the project to the home as a submodule",
            Self::NoRemote => "The project has no remote yet, so it becomes a submodule at a start after it has one",
            Self::RelativeRemote => {
                "The project's remote is a relative path, so it becomes a submodule at a start after that is a full one"
            }
            Self::NoCommit => "The project has no commit yet, so it becomes a submodule at a start after one is pushed",
            Self::NothingPushed => {
                "None of the project's commits is on its remote yet, so it becomes a submodule at a start after one is pushed"
            }
        }
    }
}
