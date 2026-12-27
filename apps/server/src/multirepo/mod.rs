//! `agent-office --multirepo`: runs the office from an office home, a folder of its own that holds the
//! repositories the office works on, and moves a repository into one.

pub mod add_missing_submodule;
pub mod begin_journal;
pub mod build_home_config;
pub mod check_repository;
pub mod checkout_state;
pub mod commit_in_home;
pub mod constants;
pub mod copy_database;
pub mod create_home;
pub mod create_home_or_put_back;
pub mod find_remote_url;
pub mod folder_kind;
pub mod is_relative_address;
pub mod is_there;
pub mod journal_line;
pub mod list_worktrees;
pub mod look_at_folder;
pub mod migrate_or_put_back;
pub mod migrate_repository;
pub mod migrated_office;
pub mod migration_journal;
pub mod multirepo_error;
pub mod open_migrated_office;
pub mod put_back;
pub mod put_back_unfinished;
pub mod read_journal;
pub mod run_git;
pub mod set_paused;
pub mod start_multirepo;
pub mod steps;
pub mod take_lock;
pub mod undo;
pub mod undo_step;
pub mod wait_for_interruption;
