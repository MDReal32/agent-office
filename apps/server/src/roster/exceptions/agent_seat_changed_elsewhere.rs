use axum::http::StatusCode;

use crate::exceptions::http_exception::HttpException;

pub fn agent_seat_changed_elsewhere(agent_id: &str) -> HttpException {
    HttpException::new(
        StatusCode::CONFLICT,
        format!(
            "the room of {agent_id} was changed elsewhere since this form opened, and saving would undo that change; copy what you typed, cancel and open {agent_id} again"
        ),
    )
}
