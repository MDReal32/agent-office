use axum::http::{HeaderMap, header};
use url::Url;

use crate::github::constants::GITHUB_CALLBACK_PATH;

/// Where GitHub sends somebody back to: the address their page is open at, since the sign-in goes on in
/// that same page. The office took the request, so that address is its own. `fallback` is for a request
/// that no page sent.
pub fn find_callback_url(headers: &HeaderMap, fallback: &str) -> String {
    headers
        .get(header::ORIGIN)
        .and_then(|origin| origin.to_str().ok())
        .and_then(|origin| Url::parse(origin).ok())
        .and_then(|origin| origin.join(GITHUB_CALLBACK_PATH).ok())
        .map_or_else(|| fallback.to_owned(), String::from)
}

#[cfg(test)]
mod tests {
    use axum::http::{HeaderMap, HeaderValue, header};

    use super::find_callback_url;

    const FALLBACK: &str = "http://192.168.1.20:3500/ooauth2/callback/github";

    #[test]
    fn comes_back_to_the_address_the_page_is_open_at() {
        let mut headers = HeaderMap::new();
        assert_eq!(find_callback_url(&headers, FALLBACK), FALLBACK);

        headers.insert(header::ORIGIN, HeaderValue::from_static("http://localhost:3500"));
        assert_eq!(
            find_callback_url(&headers, FALLBACK),
            "http://localhost:3500/ooauth2/callback/github"
        );
    }
}
