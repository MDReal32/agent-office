//! The page's build, served beside the API so the built office is one process on one port. A
//! release build carries the page inside the executable.

pub mod constants;
pub mod find_page_source;
pub mod is_page_request;
pub mod names_a_file;
pub mod page_assets;
pub mod page_file;
pub mod page_source;
pub mod serve_page;
