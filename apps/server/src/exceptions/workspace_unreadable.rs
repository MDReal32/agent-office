use std::fmt::Display;

use axum::http::StatusCode;

use super::http_exception::HttpException;

/// A file of the workspace someone broke by hand, answered with which one and why, so they can mend it.
pub fn workspace_unreadable(error: impl Display) -> HttpException {
    tracing::warn!(%error, "the workspace can't be read");
    HttpException::new(StatusCode::CONFLICT, error.to_string())
}
