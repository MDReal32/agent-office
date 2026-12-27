use axum::http::{HeaderMap, header};

use super::read_hostname::read_hostname;

pub fn read_request_hostname(headers: &HeaderMap) -> Option<String> {
    read_hostname(headers.get(header::HOST).and_then(|value| value.to_str().ok()))
}
