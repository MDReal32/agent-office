pub const PAGE_ENTRY_FILE: &str = "index.html";

/// The page's own files change only with the office, and their names stay, so a browser checks each
/// time, as Express's static files had it.
pub const PAGE_CACHE_CONTROL: &str = "public, max-age=0";
