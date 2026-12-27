//! The office's one SQLite database, `agent-office.db` at the root of the workspace it runs in,
//! opened and migrated at start.

pub mod constants;
pub mod database_error;
pub mod migrate_database;
pub mod migrations;
pub mod office_database;
pub mod open_database;
pub mod open_office_database;
pub mod open_unmigrated_database;
pub mod restrict_file_to_owner;
pub mod restrict_to_owner;
pub mod run_in_transaction;
