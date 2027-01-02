use axum::Router;
use axum::extract::{DefaultBodyLimit, Request};
use axum::middleware;

use super::office_state::OfficeState;
use crate::access::check_office_access::check_office_access;
use crate::activity::activity_controller::activity_controller;
use crate::auth::auth_controller::auth_controller;
use crate::brief::brief_controller::brief_controller;
use crate::connect::connection_controller::connection_controller;
use crate::connect::disconnection_controller::disconnection_controller;
use crate::constants::OFFICE_API_PREFIX;
use crate::desk::desk_controller::desk_controller;
use crate::http_headers::apply_http_headers::apply_http_headers;
use crate::office::office_controller::office_controller;
use crate::page::page_source::PageSource;
use crate::page::serve_page::serve_page;
use crate::roster::roster_controller::roster_controller;
use crate::work::controller::limit_stops_controller::limit_stops_controller;
use crate::work::controller::work_controller::work_controller;

/// The largest request body the office reads, room for a message's images as base64.
const REQUEST_BODY_LIMIT: usize = 25 * 1024 * 1024;

/// Every route under the API prefix behind the access checks, the page beside them when there is
/// one, and the headers on every response. The routes come in module by module as they move from
/// the Nest server.
pub fn build_office_router(state: OfficeState, page: Option<PageSource>) -> Router {
    let api = Router::new()
        .merge(auth_controller())
        .merge(office_controller())
        .merge(activity_controller())
        .merge(roster_controller())
        .merge(brief_controller())
        .merge(connection_controller())
        .merge(disconnection_controller())
        .merge(desk_controller())
        .merge(work_controller())
        .merge(limit_stops_controller());

    let settings = state.settings.clone();

    Router::new()
        .nest(OFFICE_API_PREFIX, api)
        .fallback(move |request: Request| {
            let page = page.clone();
            let settings = settings.clone();
            async move { serve_page(page, &settings, request).await }
        })
        .layer(middleware::from_fn_with_state(state.clone(), check_office_access))
        .layer(DefaultBodyLimit::max(REQUEST_BODY_LIMIT))
        .layer(middleware::from_fn(apply_http_headers))
        .with_state(state)
}
