use axum::http::StatusCode;

use crate::exceptions::http_exception::HttpException;

pub fn agent_exists(agent_id: &str) -> HttpException {
    HttpException::new(
        StatusCode::CONFLICT,
        format!("the office already has an agent called {agent_id}"),
    )
}
