use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::routing::{delete, get, post};
use axum::{Json, Router};

use super::connection_answer::ConnectionAnswer;
use super::exceptions::connection_gone::connection_gone;
use crate::access::superadmin_desk_id::SuperadminDeskId;
use crate::app::office_state::OfficeState;
use crate::exceptions::http_exception::HttpException;

/// The repository the owner is asked about, under `/v1/connection`. Only the superadmin sees and settles it.
pub fn connection_controller() -> Router<OfficeState> {
    Router::new()
        .route("/v1/connection", get(read))
        .route("/v1/connection/{id}", delete(turn_down))
        .route("/v1/connection/{id}/accept", post(accept))
}

async fn read(State(state): State<OfficeState>, _superadmin: SuperadminDeskId) -> Json<ConnectionAnswer> {
    Json(ConnectionAnswer {
        connection: state.connector.and_then(|connector| connector.connection()),
    })
}

async fn accept(
    State(state): State<OfficeState>,
    Path(id): Path<String>,
    _superadmin: SuperadminDeskId,
) -> Result<(StatusCode, Json<ConnectionAnswer>), HttpException> {
    let connection = state.connector.ok_or_else(connection_gone)?.accept(&id)?;

    Ok((
        StatusCode::ACCEPTED,
        Json(ConnectionAnswer {
            connection: Some(connection),
        }),
    ))
}

async fn turn_down(
    State(state): State<OfficeState>,
    Path(id): Path<String>,
    _superadmin: SuperadminDeskId,
) -> Result<StatusCode, HttpException> {
    state.connector.ok_or_else(connection_gone)?.turn_down(&id)?;

    Ok(StatusCode::NO_CONTENT)
}
