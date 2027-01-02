use axum::extract::Request;
use axum::http::{StatusCode, header};
use axum::response::{IntoResponse, Response};

use super::constants::{PAGE_CACHE_CONTROL, PAGE_ENTRY_FILE};
use super::is_page_request::is_page_request;
use super::names_a_file::names_a_file;
use super::page_source::PageSource;
use crate::access::exceptions::foreign_host::foreign_host;
use crate::access::is_office_request::is_office_request;
use crate::exceptions::http_exception::HttpException;
use crate::settings::office_settings::OfficeSettings;

/// Answers every request no route took. A read outside the API gets the page's file, or `index.html`
/// for a path that is no file, such as the GitHub callback, so the page's own routes load the page.
/// The page needs no sign-in but answers only at the office's own addresses, like the API, so a site
/// that rebinds its own domain to this machine can't load it. Anything else, and a file the page
/// doesn't have, gets Nest's 404.
pub async fn serve_page(page: Option<PageSource>, settings: &OfficeSettings, request: Request) -> Response {
    let method = request.method().clone();
    let path = request.uri().path().to_owned();
    let not_found = || HttpException::new(StatusCode::NOT_FOUND, format!("Cannot {method} {path}")).into_response();
    let Some(page) = page.filter(|_| is_page_request(&method, &path)) else {
        return not_found();
    };

    if !is_office_request(request.headers(), settings) {
        return foreign_host().into_response();
    }

    let entry = || (!names_a_file(&path)).then(|| page.read(PAGE_ENTRY_FILE)).flatten();
    let Some(file) = page.read(&path).or_else(entry) else {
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
