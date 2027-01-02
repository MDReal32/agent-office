use super::page_warning::PageWarning;

/// A page as the list in a brief shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListedPage {
    /// The page's path, relative to the clone's root.
    pub path: String,
    pub summary: Option<String>,
    pub warnings: Vec<PageWarning>,
}
