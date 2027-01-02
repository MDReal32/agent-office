//! The short pages a project keeps on the parts of its code, and the list of them with their warnings that
//! plan, build, fix and review briefs hold, so an agent opens only the pages its task needs.

pub mod code_page;
pub mod describe_code_pages;
pub mod describe_listed_page;
pub mod find_backticked_paths;
pub mod find_changed_files;
pub mod find_commit_warning;
pub mod find_gone_files;
pub mod find_page_warnings;
pub mod is_commit_id;
pub mod is_plain_path;
pub mod list_code_pages;
pub mod listed_page;
pub mod name_files;
pub mod page_path;
pub mod page_reading;
pub mod page_warning;
pub mod read_code_pages;
#[cfg(test)]
mod test_project;
