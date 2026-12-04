use std::fmt::Display;

use axum::http::StatusCode;

use super::http_exception::HttpException;

/// Logs a failure the caller can do nothing about, such as the database's, and answers 500 without
/// its details.
pub fn internal_server_error(error: impl Display) -> HttpException {
    tracing::error!(%error, "request failed");
    HttpException::new(StatusCode::INTERNAL_SERVER_ERROR, "Internal server error")
}
