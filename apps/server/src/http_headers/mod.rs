//! The headers every response carries: a request id, the time it took, and the `X-*` security headers
//! helmet set for the Nest server.

pub mod apply_http_headers;
pub mod constants;
pub mod is_request_id;
