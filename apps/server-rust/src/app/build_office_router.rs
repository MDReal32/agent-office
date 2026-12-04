use axum::Router;
use axum::extract::{DefaultBodyLimit, Request};
use axum::middleware;

use super::office_state::OfficeState;
use crate::http_headers::apply_http_headers::apply_http_headers;
use crate::page::page_source::PageSource;
use crate::page::serve_page::serve_page;

/// The largest request body the office reads, room for a message's images as base64.
const REQUEST_BODY_LIMIT: usize = 25 * 1024 * 1024;

/// Every route, the page beside them when there is one, and the headers on every response. The routes
/// come in module by module as they move from the Nest server.
pub fn build_office_router(state: OfficeState, page: Option<PageSource>) -> Router {
    Router::new()
        .fallback(move |request: Request| serve_page(page.clone(), request))
        .layer(DefaultBodyLimit::max(REQUEST_BODY_LIMIT))
        .layer(middleware::from_fn(apply_http_headers))
        .with_state(state)
}
