use axum::http::StatusCode;

use crate::exceptions::http_exception::HttpException;

pub fn room_changed_elsewhere(room_id: &str) -> HttpException {
    HttpException::new(
        StatusCode::CONFLICT,
        format!(
            "the {room_id} room was changed elsewhere since this form opened, and saving would undo that change; cancel and open it again"
        ),
    )
}
