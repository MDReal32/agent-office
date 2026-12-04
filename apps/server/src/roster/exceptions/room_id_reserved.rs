use axum::http::StatusCode;

use crate::exceptions::http_exception::HttpException;

pub fn room_id_reserved(room_id: &str) -> HttpException {
    HttpException::new(
        StatusCode::CONFLICT,
        format!("{room_id} is one of the office's own rooms, so no room may be called that"),
    )
}
