use super::name_files::name_files;
use crate::work::text::shorten::shorten;

const COMMIT_LIMIT: usize = 64;

/// Why an agent shouldn't trust a page as it stands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PageWarning {
    /// Files it covers that commits after its `Checked at` commit changed and that left the page alone.
    Changed(Vec<String>),
    /// Files and folders it names that the clone doesn't have.
    Gone(Vec<String>),
    NoCommit,
    UnknownCommit(String),
    NoSummary,
    /// Why the page can't be read.
    Unreadable(String),
}

impl PageWarning {
    pub fn describe(&self) -> String {
        match self {
            Self::Changed(files) => format!(
                "files it covers changed in later commits that left the page alone: {}",
                name_files(files)
            ),
            Self::Gone(files) => format!("files it names are gone: {}", name_files(files)),
            Self::NoCommit => "it names no `Checked at` commit".to_owned(),
            Self::UnknownCommit(commit) => format!(
                "its `Checked at` commit `{}` isn't in the history",
                shorten(commit, COMMIT_LIMIT)
            ),
            Self::NoSummary => "it has no summary line".to_owned(),
            Self::Unreadable(reason) => format!("it can't be read: {reason}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::PageWarning;

    #[test]
    fn names_the_files_of_a_warning() {
        let changed = PageWarning::Changed(vec!["src/list.rs".to_owned(), "src/drawer.rs".to_owned()]);

        assert_eq!(
            changed.describe(),
            "files it covers changed in later commits that left the page alone: `src/list.rs`, `src/drawer.rs`"
        );
        assert_eq!(
            PageWarning::Gone(vec!["src/old.rs".to_owned()]).describe(),
            "files it names are gone: `src/old.rs`"
        );
    }

    #[test]
    fn names_the_commit_the_history_does_not_have() {
        assert_eq!(
            PageWarning::UnknownCommit("deadbeef".to_owned()).describe(),
            "its `Checked at` commit `deadbeef` isn't in the history"
        );
    }
}
