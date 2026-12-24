use axum::http::StatusCode;

use crate::exceptions::http_exception::HttpException;

pub fn agent_draft_failed(reason: &str) -> HttpException {
    HttpException::new(
        StatusCode::BAD_GATEWAY,
        format!("Claude could not draft the agent: {reason}"),
    )
}
