use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::routing::{delete, get, post};
use axum::{Json, Router};

use super::disconnection_answer::DisconnectionAnswer;
use super::exceptions::disconnection_gone::disconnection_gone;
use crate::access::superadmin_desk_id::SuperadminDeskId;
use crate::app::office_state::OfficeState;
use crate::exceptions::http_exception::HttpException;

/// The repository the owner is asked to let go, under `/v1/disconnection`. Only the superadmin sees and
/// settles it.
pub fn disconnection_controller() -> Router<OfficeState> {
    Router::new()
        .route("/v1/disconnection", get(read))
        .route("/v1/disconnection/{id}", delete(turn_down))
        .route("/v1/disconnection/{id}/accept", post(accept))
}

async fn read(State(state): State<OfficeState>, _superadmin: SuperadminDeskId) -> Json<DisconnectionAnswer> {
    Json(DisconnectionAnswer {
        disconnection: state.disconnector.and_then(|disconnector| disconnector.disconnection()),
    })
}

async fn accept(
    State(state): State<OfficeState>,
    Path(id): Path<String>,
    _superadmin: SuperadminDeskId,
) -> Result<(StatusCode, Json<DisconnectionAnswer>), HttpException> {
    let disconnection = state.disconnector.ok_or_else(disconnection_gone)?.accept(&id)?;

    Ok((
        StatusCode::ACCEPTED,
        Json(DisconnectionAnswer {
            disconnection: Some(disconnection),
        }),
    ))
}

async fn turn_down(
    State(state): State<OfficeState>,
    Path(id): Path<String>,
    _superadmin: SuperadminDeskId,
) -> Result<StatusCode, HttpException> {
    state.disconnector.ok_or_else(disconnection_gone)?.turn_down(&id)?;

    Ok(StatusCode::NO_CONTENT)
}
