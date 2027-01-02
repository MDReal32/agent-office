use axum::extract::{Path, State};
use axum::routing::{get, put};
use axum::{Json, Router};

use super::limit_stops::LimitStops;
use crate::access::founder_desk_id::FounderDeskId;
use crate::access::superadmin_desk_id::SuperadminDeskId;
use crate::app::office_state::OfficeState;
use crate::exceptions::http_exception::HttpException;
use crate::exceptions::internal_server_error::internal_server_error;
use crate::validation::valid_json::ValidJson;
use crate::work::usage::full_hours::FullHours;
use crate::work::usage::limit_window::LimitWindow;
use crate::work::usage::stop_choice::StopChoice;
use crate::work::usage::stop_hold::StopHold;

/// Where the office stops in the plan's windows, under `/v1/limits/stops`. Anyone signed in reads it. Only
/// the superadmin, whose plan it is, sets a window's stop, takes it back to the usual, or
/// sets the hours in which the whole five-hour window may be used. A stop that ends with its window has the
/// plan read first, since an office without work doesn't keep up with it.
pub fn limit_stops_controller() -> Router<OfficeState> {
    Router::new()
        .route("/v1/limits/stops", get(stops))
        .route("/v1/limits/full-hours", put(set_full_hours))
        .route("/v1/limits/stops/{window}", put(choose_stop).delete(forget_stop))
}

async fn stops(State(state): State<OfficeState>, _founder: FounderDeskId) -> Json<LimitStops> {
    Json(LimitStops::read(&state.work.tools.usage))
}

async fn choose_stop(
    State(state): State<OfficeState>,
    Path(window): Path<LimitWindow>,
    _superadmin: SuperadminDeskId,
    ValidJson(choice): ValidJson<StopChoice>,
) -> Result<Json<LimitStops>, HttpException> {
    if choice.hold == StopHold::NextReset {
        state.work.tools.usage.refresh().await;
    }

    set_stop(&state, window, Some(choice))
}

async fn forget_stop(
    State(state): State<OfficeState>,
    Path(window): Path<LimitWindow>,
    _superadmin: SuperadminDeskId,
) -> Result<Json<LimitStops>, HttpException> {
    set_stop(&state, window, None)
}

async fn set_full_hours(
    State(state): State<OfficeState>,
    _superadmin: SuperadminDeskId,
    ValidJson(hours): ValidJson<FullHours>,
) -> Result<Json<LimitStops>, HttpException> {
    let usage = &state.work.tools.usage;
    usage.set_full_hours(hours).map_err(internal_server_error)?;

    Ok(Json(LimitStops::read(usage)))
}

fn set_stop(
    state: &OfficeState,
    window: LimitWindow,
    choice: Option<StopChoice>,
) -> Result<Json<LimitStops>, HttpException> {
    let usage = &state.work.tools.usage;
    usage.choose_stop(window, choice).map_err(internal_server_error)?;

    Ok(Json(LimitStops::read(usage)))
}
