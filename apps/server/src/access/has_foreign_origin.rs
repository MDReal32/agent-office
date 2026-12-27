use axum::http::{HeaderMap, header};
use url::Url;

use super::is_loopback_hostname::is_loopback_hostname;

/// Whether a web page of another site sent a request. A browser names the page's origin with every
/// request it sends to another site, and `null` for a page that has none, such as a local file. Any
/// loopback origin is the office's own, since the page's dev server runs on a port of its own; in the
/// local network only the office's exact address is.
pub fn has_foreign_origin(headers: &HeaderMap, office_url: &str) -> bool {
    let Some(origin) = headers.get(header::ORIGIN) else {
        return false;
    };
    let Some(origin) = origin.to_str().ok().and_then(|origin| Url::parse(origin).ok()) else {
        return true;
    };
    if origin.host_str().is_some_and(is_loopback_hostname) {
        return false;
    }

    !Url::parse(office_url).is_ok_and(|office_url| office_url.origin() == origin.origin())
}

#[cfg(test)]
mod tests {
    use axum::http::{HeaderMap, HeaderValue, header};

    use super::has_foreign_origin;

    const IN_THE_NETWORK: &str = "http://192.168.1.20:3500";

    fn from_origin(origin: &'static str) -> bool {
        let mut headers = HeaderMap::new();
        headers.insert(header::ORIGIN, HeaderValue::from_static(origin));

        has_foreign_origin(&headers, IN_THE_NETWORK)
    }

    #[test]
    fn takes_only_its_own_page_a_loopback_page_or_no_page_for_its_own() {
        assert!(!has_foreign_origin(&HeaderMap::new(), IN_THE_NETWORK));
        assert!(!from_origin("http://localhost:3500"));
        assert!(!from_origin("http://127.0.0.1:3000"));
        assert!(!from_origin("http://[::1]:3500"));
        assert!(!from_origin("http://192.168.1.20:3500"));
        assert!(from_origin("http://192.168.1.20:8080"));
        assert!(from_origin("https://192.168.1.20:3500"));
        assert!(from_origin("http://192.168.1.21:3500"));
        assert!(from_origin("https://attacker.example"));
        assert!(from_origin("http://localhost.attacker.example"));
        assert!(from_origin("null"));
    }
}
