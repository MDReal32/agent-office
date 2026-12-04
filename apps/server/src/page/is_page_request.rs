use axum::http::Method;

use crate::constants::OFFICE_API_PREFIX;

/// Whether a request is for the page rather than the API: a read of any path outside the API's prefix.
pub fn is_page_request(method: &Method, path: &str) -> bool {
    let reads = method == Method::GET || method == Method::HEAD;
    let api = path == OFFICE_API_PREFIX || path.starts_with(&format!("{OFFICE_API_PREFIX}/"));

    reads && !api
}

#[cfg(test)]
mod tests {
    use axum::http::Method;

    use super::is_page_request;

    #[test]
    fn takes_reads_outside_the_api_for_the_page() {
        for (method, path) in [
            (Method::GET, "/"),
            (Method::GET, "/assets/index.js"),
            (Method::HEAD, "/ooauth2/callback/github"),
            (Method::GET, "/api/officer"),
        ] {
            assert!(is_page_request(&method, path), "{method} {path}");
        }
    }

    #[test]
    fn leaves_the_api_and_writes_to_the_api() {
        for (method, path) in [
            (Method::GET, "/api/office"),
            (Method::GET, "/api/office/v1/floor-plan"),
            (Method::POST, "/"),
            (Method::POST, "/api/office/v1/messages"),
        ] {
            assert!(!is_page_request(&method, path), "{method} {path}");
        }
    }
}
