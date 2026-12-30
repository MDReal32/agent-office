use axum::extract::{Path, State};
use axum::routing::get;
use axum::{Json, Router};

use super::desk_details::DeskDetails;
use super::read_desk_details::read_desk_details;
use crate::access::founder_desk_id::FounderDeskId;
use crate::app::office_state::OfficeState;
use crate::exceptions::http_exception::HttpException;

/// `GET /v1/desks/{desk_id}`, who sits at a desk and what they are there for, for anyone signed in. A desk that is
/// gone, as a session's may be by now, answers as one the office knows nothing of.
pub fn desk_controller() -> Router<OfficeState> {
    Router::new().route("/v1/desks/{desk_id}", get(details))
}

async fn details(
    State(state): State<OfficeState>,
    Path(desk_id): Path<String>,
    _founder: FounderDeskId,
) -> Result<Json<DeskDetails>, HttpException> {
    let plan = state.floor_plan.current();
    let Some(desk) = plan.occupants.iter().find(|desk| desk.id == desk_id) else {
        return Ok(Json(DeskDetails::default()));
    };

    read_desk_details(&state, desk).map(Json)
}
