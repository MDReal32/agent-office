use super::code_page::CodePage;

/// What reading one file of the folder of the pages gave.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PageReading {
    Read(CodePage),
    /// The page's path, relative to the clone's root, and why it can't be read.
    Unreadable {
        path: String,
        reason: String,
    },
}
