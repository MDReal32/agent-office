use axum::http::StatusCode;

use crate::exceptions::http_exception::HttpException;

pub fn brief_question_gone(question: &str) -> HttpException {
    HttpException::new(
        StatusCode::CONFLICT,
        format!("the company brief no longer asks: {question}"),
    )
}
