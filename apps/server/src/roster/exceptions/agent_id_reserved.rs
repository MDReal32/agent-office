use axum::http::StatusCode;

use crate::exceptions::http_exception::HttpException;

pub fn agent_id_reserved(agent_id: &str) -> HttpException {
    HttpException::new(
        StatusCode::CONFLICT,
        format!("{agent_id} is kept for the office's own desks, so no agent may be called that"),
    )
}
