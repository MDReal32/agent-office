//! The headers every response carries: a request id, the time it took, the content policy and the `X-*`
//! security headers.

pub mod apply_http_headers;
pub mod constants;
pub mod is_request_id;
