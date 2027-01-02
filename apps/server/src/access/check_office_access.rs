use axum::extract::{Request, State};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};

use super::authorize_api_request::authorize_api_request;
use crate::app::office_state::OfficeState;
use crate::constants::OFFICE_API_PREFIX;

/// Guards every API route, unknown ones included, so a route added later is never left open by
/// mistake. The office starts agents that can read the repository and change it, so every route but
/// sign-in and the hooks' activity needs an office access token, and the founder it was issued to
/// goes on the request as their `FounderDeskId`.
pub async fn check_office_access(State(state): State<OfficeState>, mut request: Request, next: Next) -> Response {
    let Some(api_path) = request.uri().path().strip_prefix(OFFICE_API_PREFIX).map(str::to_owned) else {
        return next.run(request).await;
    };

    match authorize_api_request(&state, &request, &api_path) {
        Ok(Some(founder_desk_id)) => {
            request.extensions_mut().insert(founder_desk_id);
            next.run(request).await
        }
        Ok(None) => next.run(request).await,
        Err(exception) => exception.into_response(),
    }
}
