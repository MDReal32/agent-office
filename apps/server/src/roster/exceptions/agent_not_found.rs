use axum::http::StatusCode;

use crate::exceptions::http_exception::HttpException;

pub fn agent_not_found(agent_id: &str) -> HttpException {
    HttpException::new(
        StatusCode::NOT_FOUND,
        format!("the office has no agent called {agent_id}"),
    )
}
