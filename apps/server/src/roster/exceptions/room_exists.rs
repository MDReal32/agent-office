use axum::http::StatusCode;

use crate::exceptions::http_exception::HttpException;

pub fn room_exists(room_id: &str) -> HttpException {
    HttpException::new(
        StatusCode::CONFLICT,
        format!("the office already has a room called {room_id}"),
    )
}
