use axum::http::{HeaderMap, header};

use super::is_loopback_hostname::is_loopback_hostname;
use super::read_hostname::read_hostname;

/// Whether a request names a loopback host, which stops a web page that rebinds its own domain to
/// 127.0.0.1 from reaching the office.
pub fn is_loopback_request(headers: &HeaderMap) -> bool {
    let host = headers.get(header::HOST).and_then(|value| value.to_str().ok());

    read_hostname(host).is_some_and(|hostname| is_loopback_hostname(&hostname))
}
