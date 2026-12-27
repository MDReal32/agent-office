use std::collections::BTreeMap;
use std::sync::PoisonError;

use rusqlite::params;

use crate::database::office_database::OfficeDatabase;

/// Keeps what each project's agents used of the plan, in the dollars Claude Code counts it in.
#[derive(Debug, Clone)]
pub struct CostStoreService {
    database: OfficeDatabase,
}

impl CostStoreService {
    pub fn new(database: OfficeDatabase) -> Self {
        Self { database }
    }

    pub fn note(&self, project: &str, at: i64, cost_usd: f64) -> rusqlite::Result<()> {
        self.database.lock().unwrap_or_else(PoisonError::into_inner).execute(
            "INSERT INTO work_costs (project, at, cost_usd) VALUES (?1, ?2, ?3)",
            params![project, at, cost_usd],
        )?;

        Ok(())
    }

    pub fn costs_since(&self, at: i64) -> rusqlite::Result<BTreeMap<String, f64>> {
        self.database
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .prepare("SELECT project, SUM(cost_usd) FROM work_costs WHERE at >= ?1 GROUP BY project")?
            .query_map([at], |row| Ok((row.get(0)?, row.get(1)?)))?
            .collect()
    }
}
