use super::constants::PAGE_ENTRY_FILE;
use super::page_source::PageSource;

/// The page inside the executable, or None while there is none, as in development, where Vite's dev
/// server serves the page instead.
pub fn find_page_source() -> Option<PageSource> {
    let source = PageSource::Embedded;
    source.read(PAGE_ENTRY_FILE).map(|_| source)
}
