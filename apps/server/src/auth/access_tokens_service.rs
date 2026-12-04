use std::sync::PoisonError;

use rusqlite::OptionalExtension;

use super::constants::{ACCESS_TOKEN_BYTES, ACCESS_TOKEN_TTL_MS};
use super::generate_secret::generate_secret;
use super::hash_secret::hash_secret;
use super::now_millis::now_millis;
use super::office_session::OfficeSession;
use crate::database::office_database::OfficeDatabase;
use crate::exceptions::http_exception::HttpException;
use crate::exceptions::internal_server_error::internal_server_error;

/// The office's access tokens are kept in its database, so restarting the office signs nobody out.
/// Only each token's hash is kept, with the desk of the founder it was issued to and when it expires.
#[derive(Debug, Clone)]
pub struct AccessTokensService {
    database: OfficeDatabase,
}

impl AccessTokensService {
    pub fn new(database: OfficeDatabase) -> Self {
        Self { database }
    }

    pub fn issue(&self, founder_desk_id: &str, superadmin: bool) -> Result<OfficeSession, HttpException> {
        let access_token = generate_secret(ACCESS_TOKEN_BYTES).map_err(internal_server_error)?;
        let now = now_millis();
        let connection = self.database.lock().unwrap_or_else(PoisonError::into_inner);
        connection
            .execute("DELETE FROM access_tokens WHERE expires_at <= ?1", [now])
            .map_err(internal_server_error)?;
        connection
            .execute(
                "INSERT INTO access_tokens (token_hash, founder_desk_id, expires_at) VALUES (?1, ?2, ?3)",
                rusqlite::params![hash_secret(&access_token), founder_desk_id, now + ACCESS_TOKEN_TTL_MS],
            )
            .map_err(internal_server_error)?;

        Ok(OfficeSession {
            access_token,
            expires_in: ACCESS_TOKEN_TTL_MS / 1000,
            superadmin,
        })
    }

    /// The desk of the founder a token was issued to, or None for a token that expired or was never
    /// issued.
    pub fn find_founder_desk_id(&self, access_token: &str) -> Result<Option<String>, HttpException> {
        let connection = self.database.lock().unwrap_or_else(PoisonError::into_inner);
        connection
            .query_row(
                "SELECT founder_desk_id FROM access_tokens WHERE token_hash = ?1 AND expires_at > ?2",
                rusqlite::params![hash_secret(access_token), now_millis()],
                |row| row.get(0),
            )
            .optional()
            .map_err(internal_server_error)
    }
}
