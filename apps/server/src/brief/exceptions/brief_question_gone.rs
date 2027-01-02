use axum::http::StatusCode;

use crate::exceptions::http_exception::HttpException;

pub fn brief_question_gone() -> HttpException {
    HttpException::new(
        StatusCode::CONFLICT,
        "the company brief no longer asks a question you answered; open it again",
    )
}
