use std::sync::Arc;

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Redirect, Response};

use super::owner_sign_in::OwnerSignIn;
use super::show_sign_in_page::show_sign_in_page;

/// Sends who opened the link from the terminal on to GitHub.
pub async fn start_owner_sign_in(State(sign_in): State<Arc<OwnerSignIn>>, Path(secret): Path<String>) -> Response {
    if secret != sign_in.link_secret {
        return show_sign_in_page(
            StatusCode::NOT_FOUND,
            "This link doesn't work",
            "Open the one setup shows in the terminal.",
        );
    }

    match sign_in.start() {
        Ok(url) => Redirect::to(&url).into_response(),
        Err(problem) => problem.into_response(),
    }
}
