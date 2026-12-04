use axum::http::StatusCode;

use crate::exceptions::http_exception::HttpException;

pub fn agent_built_in(agent_id: &str) -> HttpException {
    HttpException::new(
        StatusCode::CONFLICT,
        format!("{agent_id} is built into the office, so it can be changed but not removed"),
    )
}
