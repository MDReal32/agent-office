use axum::http::{HeaderMap, header};
use url::Url;

use super::is_loopback_hostname::is_loopback_hostname;

/// Whether a web page of another site sent a request. A browser names the page's origin with every
/// request it sends to another site, and `null` for a page that has none, such as a local file. Any
/// loopback origin is the office's own, since the page's dev server runs on a port of its own.
pub fn has_foreign_origin(headers: &HeaderMap) -> bool {
    let Some(origin) = headers.get(header::ORIGIN) else {
        return false;
    };
    let origin = origin.to_str().ok().and_then(|origin| Url::parse(origin).ok());

    !origin
        .as_ref()
        .and_then(Url::host_str)
        .is_some_and(is_loopback_hostname)
}

#[cfg(test)]
mod tests {
    use axum::http::{HeaderMap, HeaderValue, header};

    use super::has_foreign_origin;

    fn from_origin(origin: &'static str) -> bool {
        let mut headers = HeaderMap::new();
        headers.insert(header::ORIGIN, HeaderValue::from_static(origin));

        has_foreign_origin(&headers)
    }

    #[test]
    fn takes_only_a_loopback_page_or_no_page_for_its_own() {
        assert!(!has_foreign_origin(&HeaderMap::new()));
        assert!(!from_origin("http://localhost:3500"));
        assert!(!from_origin("http://127.0.0.1:3000"));
        assert!(!from_origin("http://[::1]:3500"));
        assert!(from_origin("https://attacker.example"));
        assert!(from_origin("http://localhost.attacker.example"));
        assert!(from_origin("null"));
    }
}
