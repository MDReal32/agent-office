use axum::extract::State;
use axum::routing::get;
use axum::{Json, Router};

use super::work_overview::WorkOverview;
use crate::access::founder_desk_id::FounderDeskId;
use crate::app::office_state::OfficeState;
use crate::exceptions::http_exception::HttpException;
use crate::exceptions::internal_server_error::internal_server_error;

/// `GET /v1/work`, what the office works on by itself, for anyone signed in.
pub fn work_controller() -> Router<OfficeState> {
    Router::new().route("/v1/work", get(overview))
}

async fn overview(
    State(state): State<OfficeState>,
    _founder: FounderDeskId,
) -> Result<Json<WorkOverview>, HttpException> {
    WorkOverview::read(&state.work).map(Json).map_err(internal_server_error)
}
