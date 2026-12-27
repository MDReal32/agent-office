//! The projects' repositories as the office works in them: a clone of its own for each project, one
//! for each step under way, and the only push there is, which refuses the branch the owner merges to.

pub mod constants;
pub mod is_under;
pub mod merge_outcome;
pub mod project_repository;
#[cfg(test)]
mod project_repository_tests;
pub mod repository_error;
pub mod step_folders;
