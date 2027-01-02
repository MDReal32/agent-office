use std::time::Instant;

use axum::extract::Request;
use axum::http::HeaderValue;
use axum::middleware::Next;
use axum::response::Response;
use uuid::Uuid;

use super::constants::{REQUEST_ID_HEADER, RESPONSE_TIME_HEADER, SECURITY_HEADERS};
use super::is_request_id::is_request_id;

/// Runs ahead of every route, so 404s and errors carry the headers too. It keeps a well-formed
/// request id the caller sent, or makes one, and answers it.
pub async fn apply_http_headers(mut request: Request, next: Next) -> Response {
    let started = Instant::now();
    let inbound = request
        .headers()
        .get(REQUEST_ID_HEADER)
        .and_then(|value| value.to_str().ok())
        .filter(|value| is_request_id(value))
        .map(str::to_owned);
    let request_id = inbound.unwrap_or_else(|| Uuid::new_v4().to_string());
    let request_id = HeaderValue::from_str(&request_id).unwrap_or_else(|_| HeaderValue::from_static("invalid"));
    request.headers_mut().insert(REQUEST_ID_HEADER, request_id.clone());

    let mut response = next.run(request).await;
    let headers = response.headers_mut();
    headers.insert(REQUEST_ID_HEADER, request_id);
    for (name, value) in SECURITY_HEADERS {
        headers.insert(name, HeaderValue::from_static(value));
    }
    let elapsed = format!("{:.3}ms", started.elapsed().as_secs_f64() * 1000.0);
    if let Ok(value) = HeaderValue::from_str(&elapsed) {
        headers.insert(RESPONSE_TIME_HEADER, value);
    }

    response
}
