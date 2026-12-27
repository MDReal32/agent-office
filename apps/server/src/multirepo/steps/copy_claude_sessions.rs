use std::path::Path;

use rusqlite::{Connection, OptionalExtension};

use crate::claude::claude_project_folder_name::claude_project_folder_name;
use crate::claude::constants::{CLAUDE_PROJECTS_DIRECTORY, PROJECT_DIRECTORY_NAME_LIMIT};
use crate::claude::find_claude_config_directory::find_claude_config_directory;
use crate::claude::find_session_file::find_session_file;
use crate::database::open_unmigrated_database::open_unmigrated_database;
use crate::multirepo::migration_journal::MigrationJournal;
use crate::multirepo::multirepo_error::MultirepoError;
use crate::settings::environment::Environment;

const SESSION_TABLES: [&str; 2] = ["pm_session", "agent_sessions"];

/// Claude Code keeps a conversation under the path it ran in. This gives it a copy of those the
/// office goes on with under the repository's new path, so nobody in the office forgets what was said.
pub fn copy_claude_sessions(
    database_file: &Path,
    old_root: &Path,
    repository: &Path,
    environment: &Environment,
    journal: &mut MigrationJournal,
) -> Result<(), MultirepoError> {
    let folder_name = claude_project_folder_name(repository);
    let Some(config) = find_claude_config_directory(environment) else {
        return Ok(());
    };
    if folder_name.len() > PROJECT_DIRECTORY_NAME_LIMIT {
        tracing::warn!("the new path is too long to take the office's conversations along: they start anew");
        return Ok(());
    }

    let folder = config.join(CLAUDE_PROJECTS_DIRECTORY).join(folder_name);
    for session_id in read_session_ids(&open_unmigrated_database(database_file)?)? {
        let Some(file) = find_session_file(&session_id, old_root, environment) else {
            continue;
        };
        let copy = folder.join(file.file_name().unwrap_or_default());
        if copy.exists() {
            continue;
        }
        if !folder.exists() {
            journal.create_folder(&folder)?;
        }
        journal.copy_file(&file, &copy)?;
    }

    Ok(())
}

fn read_session_ids(connection: &Connection) -> rusqlite::Result<Vec<String>> {
    let mut session_ids = Vec::new();
    for table in SESSION_TABLES {
        let is_there = connection
            .query_row(
                "SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = ?1",
                [table],
                |_| Ok(()),
            )
            .optional()?
            .is_some();
        if is_there {
            let mut sessions = connection.prepare(&format!("SELECT session_id FROM {table}"))?;
            for session_id in sessions.query_map([], |row| row.get(0))? {
                session_ids.push(session_id?);
            }
        }
    }

    Ok(session_ids)
}
