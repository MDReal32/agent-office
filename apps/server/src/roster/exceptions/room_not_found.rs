use axum::http::StatusCode;

use crate::exceptions::http_exception::HttpException;

pub fn room_not_found(room_id: &str) -> HttpException {
    HttpException::new(
        StatusCode::NOT_FOUND,
        format!("the office has no room called {room_id}"),
    )
}
