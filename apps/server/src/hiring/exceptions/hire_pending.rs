use axum::http::StatusCode;

use crate::exceptions::http_exception::HttpException;

pub fn hire_pending(agent_id: &str, url: &str) -> HttpException {
    HttpException::new(
        StatusCode::CONFLICT,
        format!("{agent_id} is already being hired in {url}"),
    )
}
