use axum::http::StatusCode;

use crate::exceptions::http_exception::HttpException;

pub fn browser_request() -> HttpException {
    HttpException::new(
        StatusCode::FORBIDDEN,
        "activity is reported by Claude Code's hooks, never by a web page",
    )
}
