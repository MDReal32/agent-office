use axum::http::StatusCode;

use crate::exceptions::http_exception::HttpException;

pub fn pm_session_ended() -> HttpException {
    HttpException::new(
        StatusCode::SERVICE_UNAVAILABLE,
        "PM's session has ended, so PM takes no messages until the office restarts",
    )
}
