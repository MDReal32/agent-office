use std::sync::PoisonError;

use rusqlite::OptionalExtension;

use super::constants::FOUNDER_DESK_PREFIX;
use crate::database::office_database::OfficeDatabase;
use crate::exceptions::http_exception::HttpException;
use crate::exceptions::internal_server_error::internal_server_error;

/// The person who signs in to the office first becomes its superadmin, for good. Their GitHub login is
/// kept in the database's one superadmin row, which the first claim writes, so two first sign-ins at
/// once can't both win.
#[derive(Debug, Clone)]
pub struct SuperadminService {
    database: OfficeDatabase,
}

impl SuperadminService {
    pub fn new(database: OfficeDatabase) -> Self {
        Self { database }
    }

    /// Makes `login` the superadmin when there is none yet, and answers whether `login` is the
    /// superadmin.
    pub fn claim(&self, login: &str) -> Result<bool, HttpException> {
        {
            let connection = self.database.lock().unwrap_or_else(PoisonError::into_inner);
            connection
                .execute(
                    "INSERT INTO superadmin (id, login) VALUES (1, ?1) ON CONFLICT (id) DO NOTHING",
                    [login],
                )
                .map_err(internal_server_error)?;
        }

        Ok(self
            .find()?
            .is_some_and(|superadmin| superadmin.eq_ignore_ascii_case(login)))
    }

    /// Whether a founder desk, which is named after its GitHub login, is the superadmin's.
    pub fn owns_desk(&self, founder_desk_id: &str) -> Result<bool, HttpException> {
        Ok(self
            .find()?
            .is_some_and(|login| founder_desk_id.eq_ignore_ascii_case(&format!("{FOUNDER_DESK_PREFIX}{login}"))))
    }

    /// The superadmin's GitHub login, or None before anyone has signed in.
    pub fn find(&self) -> Result<Option<String>, HttpException> {
        let connection = self.database.lock().unwrap_or_else(PoisonError::into_inner);
        connection
            .query_row("SELECT login FROM superadmin WHERE id = 1", [], |row| row.get(0))
            .optional()
            .map_err(internal_server_error)
    }
}
