use axum::http::StatusCode;

use crate::exceptions::http_exception::HttpException;

pub fn department_taken(department: &str, room_id: &str) -> HttpException {
    HttpException::new(
        StatusCode::CONFLICT,
        format!("the {department} department already sits in the {room_id} room"),
    )
}
