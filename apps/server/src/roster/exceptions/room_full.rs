use axum::http::StatusCode;

use crate::exceptions::http_exception::HttpException;
use crate::roster::constants::ROOM_DEPARTMENTS_MAX;

pub fn room_full(room_id: &str) -> HttpException {
    HttpException::new(
        StatusCode::CONFLICT,
        format!("the {room_id} room already holds {ROOM_DEPARTMENTS_MAX} departments, the most a room can"),
    )
}
