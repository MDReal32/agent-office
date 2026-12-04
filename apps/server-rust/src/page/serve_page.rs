use axum::extract::Request;
use axum::http::{StatusCode, header};
use axum::response::{IntoResponse, Response};

use super::constants::{PAGE_CACHE_CONTROL, PAGE_ENTRY_FILE};
use super::is_page_request::is_page_request;
use super::page_source::PageSource;
use crate::access::is_loopback_hostname::is_loopback_hostname;
use crate::access::read_hostname::read_hostname;
use crate::exceptions::http_exception::HttpException;

/// Answers every request no route took. A read outside the API gets the page's file, or `index.html`
/// for a path that is no file, such as the GitHub callback, so the page's own routes load the page.
/// The page needs no sign-in but answers only a loopback host, like the API, so a site that rebinds
/// its own domain to this machine can't load it. Anything else gets Nest's 404.
pub async fn serve_page(page: Option<PageSource>, request: Request) -> Response {
    let method = request.method().clone();
    let path = request.uri().path().to_owned();
    let not_found = || HttpException::new(StatusCode::NOT_FOUND, format!("Cannot {method} {path}")).into_response();
    let Some(page) = page.filter(|_| is_page_request(&method, &path)) else {
        return not_found();
    };

    let host = request
        .headers()
        .get(header::HOST)
        .and_then(|value| value.to_str().ok());
    if !read_hostname(host).is_some_and(|hostname| is_loopback_hostname(&hostname)) {
        return HttpException::new(StatusCode::FORBIDDEN, "the office answers only on a loopback host").into_response();
    }

    let Some(file) = page.read(&path).or_else(|| page.read(PAGE_ENTRY_FILE)) else {
        return not_found();
    };

    (
        [
            (header::CONTENT_TYPE, file.media_type),
            (header::CACHE_CONTROL, PAGE_CACHE_CONTROL.to_owned()),
        ],
        file.bytes,
    )
        .into_response()
}
