use axum::http::{HeaderMap, header};

use super::constants::JSON_MEDIA_TYPE;

/// Whether a request's body is JSON, whatever parameters its media type carries.
pub fn is_json_request(headers: &HeaderMap) -> bool {
    headers
        .get(header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .and_then(|content_type| content_type.split(';').next())
        .is_some_and(|media_type| media_type.trim().eq_ignore_ascii_case(JSON_MEDIA_TYPE))
}

#[cfg(test)]
mod tests {
    use axum::http::{HeaderMap, HeaderValue, header};

    use super::is_json_request;

    fn with_content_type(content_type: &'static str) -> HeaderMap {
        let mut headers = HeaderMap::new();
        headers.insert(header::CONTENT_TYPE, HeaderValue::from_static(content_type));
        headers
    }

    #[test]
    fn accepts_json_with_or_without_a_charset_only() {
        assert!(is_json_request(&with_content_type("application/json")));
        assert!(is_json_request(&with_content_type("application/json; charset=utf-8")));
        assert!(!is_json_request(&with_content_type("text/plain")));
        assert!(!is_json_request(&HeaderMap::new()));
    }
}
