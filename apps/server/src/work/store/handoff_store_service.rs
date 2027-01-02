use std::sync::{MutexGuard, PoisonError};

use rusqlite::{Connection, params};
use serde::de::DeserializeOwned;

use super::rows::{parse, to_json, write};
use crate::database::office_database::OfficeDatabase;
use crate::work::handoffs::handoff::Handoff;
use crate::work::handoffs::handoff_summary::HandoffSummary;
use crate::work::handoffs::handoff_writer::HandoffWriter;

/// Keeps what every run left for the next, and the summaries of it. Nothing is ever taken out.
#[derive(Debug, Clone)]
pub struct HandoffStoreService {
    database: OfficeDatabase,
}

impl HandoffStoreService {
    pub fn new(database: OfficeDatabase) -> Self {
        Self { database }
    }

    pub fn add(&self, writer: HandoffWriter, handoff: Handoff) -> rusqlite::Result<()> {
        let mut connection = self.lock();
        let transaction = connection.transaction()?;
        transaction.execute(
            "INSERT INTO work_handoffs (task_id, role, body) VALUES (?1, ?2, '')",
            params![writer.task_id, writer.role.name()],
        )?;
        let id = transaction.last_insert_rowid();
        write(&transaction, "work_handoffs", id, &Handoff { id, ..handoff })?;

        transaction.commit()
    }

    /// What was left after the handoff with this id, oldest first.
    pub fn handoffs_after(&self, writer: HandoffWriter, id: i64) -> rusqlite::Result<Vec<Handoff>> {
        self.select("work_handoffs", writer, id)
    }

    pub fn add_summary(&self, writer: HandoffWriter, summary: &HandoffSummary) -> rusqlite::Result<()> {
        self.lock().execute(
            "INSERT INTO work_handoff_summaries (task_id, role, body) VALUES (?1, ?2, ?3)",
            params![writer.task_id, writer.role.name(), to_json(summary)?],
        )?;

        Ok(())
    }

    pub fn summaries(&self, writer: HandoffWriter) -> rusqlite::Result<Vec<HandoffSummary>> {
        self.select("work_handoff_summaries", writer, 0)
    }

    fn select<T: DeserializeOwned>(&self, table: &str, writer: HandoffWriter, after: i64) -> rusqlite::Result<Vec<T>> {
        let bodies = self
            .lock()
            .prepare(&format!(
                "SELECT body FROM {table} WHERE task_id = ?1 AND role = ?2 AND id > ?3 ORDER BY id"
            ))?
            .query_map(params![writer.task_id, writer.role.name(), after], |row| {
                row.get::<_, String>(0)
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?;

        bodies.iter().map(|body| parse(body)).collect()
    }

    fn lock(&self) -> MutexGuard<'_, Connection> {
        self.database.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
