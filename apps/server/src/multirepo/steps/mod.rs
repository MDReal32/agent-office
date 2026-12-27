//! The steps that move a repository into an office home, in the order they are taken.

pub mod add_submodule;
pub mod copy_claude_sessions;
pub mod move_database;
pub mod move_repository;
pub mod repair_worktrees;
pub mod save_and_stop_office;
pub mod start_home_repository;
pub mod write_home_files;
