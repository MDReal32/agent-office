use axum::http::StatusCode;

use crate::exceptions::http_exception::HttpException;

pub fn superadmin_required() -> HttpException {
    HttpException::new(
        StatusCode::FORBIDDEN,
        "only the office's superadmin may change its rooms and agents",
    )
}
