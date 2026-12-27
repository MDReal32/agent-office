use std::path::Path;
use std::time::Duration;

use rusqlite::{Connection, OptionalExtension};
use tokio::time::{Instant, sleep};

use crate::database::open_unmigrated_database::open_unmigrated_database;
use crate::launch::end_office::end_office;
use crate::multirepo::constants::{DATABASE_BUSY_TIMEOUT, SAVE_MARGIN, SAVE_POLL};
use crate::multirepo::migration_journal::MigrationJournal;
use crate::multirepo::multirepo_error::MultirepoError;
use crate::multirepo::set_paused::set_paused;
use crate::work::service::constants::{PAUSED, TICK};
use crate::work::tasks::task_state::TaskState;
use crate::workspace::load_office_config::load_office_config;
use crate::workspace::office_layout::OfficeLayout;

/// Has the agents of the running office write down where they are, as a pause by the owner does, and
/// then stops the office. Answers whether it was paused only for this.
pub async fn save_and_stop_office(
    layout: &OfficeLayout,
    journal: &mut MigrationJournal,
) -> Result<bool, MultirepoError> {
    let save_minutes = load_office_config(&layout.config_file)?.work.save_minutes;
    let limit = Duration::from_secs(save_minutes * 60) + SAVE_MARGIN;
    let is_paused_now = pause(&layout.database_file, journal)?;
    wait_until_saved(&layout.database_file, is_paused_now, limit).await?;
    end_office(layout).await?;

    Ok(is_paused_now)
}

fn pause(database_file: &Path, journal: &mut MigrationJournal) -> Result<bool, MultirepoError> {
    let connection = open(database_file)?;
    let paused: Option<String> = connection
        .query_row("SELECT value FROM work_values WHERE name = ?1", [PAUSED], |row| {
            row.get(0)
        })
        .optional()?;
    if paused.as_deref() == Some("true") {
        return Ok(false);
    }
    journal.note_pause(database_file)?;
    set_paused(database_file, true)?;

    Ok(true)
}

/// An office that has work to start may just have looked, and start one more step before it sees the
/// pause.
async fn wait_until_saved(database_file: &Path, is_paused_now: bool, limit: Duration) -> Result<(), MultirepoError> {
    let connection = open(database_file)?;
    let started = Instant::now();
    let may_start_more = is_paused_now && count_tasks(&connection, &[TaskState::Waiting, TaskState::Interrupted])? > 0;
    let earliest = if may_start_more {
        TICK + SAVE_POLL
    } else {
        Duration::ZERO
    };
    while count_tasks(&connection, &[TaskState::Running])? > 0 || started.elapsed() < earliest {
        if started.elapsed() > limit {
            return Err(MultirepoError::NeverSaved);
        }
        sleep(SAVE_POLL).await;
    }

    Ok(())
}

fn open(database_file: &Path) -> rusqlite::Result<Connection> {
    let connection = open_unmigrated_database(database_file)?;
    connection.busy_timeout(DATABASE_BUSY_TIMEOUT)?;

    Ok(connection)
}

fn count_tasks(connection: &Connection, states: &[TaskState]) -> rusqlite::Result<usize> {
    let mut tasks = connection.prepare("SELECT json_extract(body, '$.state') FROM work_tasks")?;
    let counted: Vec<String> = tasks.query_map([], |row| row.get(0))?.collect::<Result<_, _>>()?;

    Ok(counted
        .iter()
        .filter(|&counted| states.iter().any(|state| serde_json::json!(state) == counted.as_str()))
        .count())
}

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};
    use std::time::Duration;

    use super::{pause, wait_until_saved};
    use crate::database::open_database::open_database;
    use crate::multirepo::migration_journal::MigrationJournal;
    use crate::multirepo::multirepo_error::MultirepoError;

    fn make_database(folder: &Path, state: &str) -> PathBuf {
        let file = folder.join("agent-office.db");
        let (connection, _) = open_database(&file).unwrap();
        let body = serde_json::json!({ "state": state }).to_string();
        connection
            .execute("INSERT INTO work_tasks (body) VALUES (?1)", [body])
            .unwrap();

        file
    }

    fn is_paused(file: &Path) -> bool {
        let (connection, _) = open_database(file).unwrap();
        connection
            .query_row("SELECT value FROM work_values WHERE name = 'paused'", [], |row| {
                row.get::<_, String>(0)
            })
            .is_ok_and(|value| value == "true")
    }

    #[tokio::test]
    async fn pauses_once_and_the_way_back_resumes() {
        let folder = tempfile::tempdir().unwrap();
        let file = make_database(folder.path(), "done");
        let mut journal = MigrationJournal::begin(folder.path()).unwrap();

        assert!(pause(&file, &mut journal).unwrap());
        assert!(is_paused(&file));
        assert!(!pause(&file, &mut journal).unwrap());

        journal.undo_all().unwrap();
        assert!(!is_paused(&file));
    }

    #[tokio::test]
    async fn waits_for_the_running_agents_and_not_forever() {
        let folder = tempfile::tempdir().unwrap();
        let file = make_database(folder.path(), "running");
        let short = Duration::from_millis(50);

        let error = wait_until_saved(&file, false, short).await.unwrap_err();
        assert!(matches!(error, MultirepoError::NeverSaved));

        let saving = file.clone();
        let agent = tokio::task::spawn_blocking(move || {
            std::thread::sleep(Duration::from_millis(200));
            let (connection, _) = open_database(&saving).unwrap();
            connection
                .execute(r#"UPDATE work_tasks SET body = '{"state":"interrupted"}'"#, [])
                .unwrap();
        });
        wait_until_saved(&file, false, Duration::from_secs(20)).await.unwrap();
        agent.await.unwrap();
    }
}
