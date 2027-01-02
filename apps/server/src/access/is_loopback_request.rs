use axum::http::HeaderMap;

use super::is_loopback_hostname::is_loopback_hostname;
use super::read_request_hostname::read_request_hostname;

/// Whether a request names a loopback host, which stops a web page that rebinds its own domain to
/// 127.0.0.1 from reaching the office.
pub fn is_loopback_request(headers: &HeaderMap) -> bool {
    read_request_hostname(headers).is_some_and(|hostname| is_loopback_hostname(&hostname))
}
