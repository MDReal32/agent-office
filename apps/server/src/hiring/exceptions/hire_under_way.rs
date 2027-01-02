use axum::http::StatusCode;

use crate::exceptions::http_exception::HttpException;

pub fn hire_under_way(agent_id: &str) -> HttpException {
    HttpException::new(
        StatusCode::CONFLICT,
        format!("{agent_id} is already being hired; HR is writing the pull request"),
    )
}
