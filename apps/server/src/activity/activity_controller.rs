use axum::Router;
use axum::extract::State;
use axum::http::StatusCode;
use axum::routing::post;

use super::hook_activity::HookActivity;
use crate::app::office_state::OfficeState;
use crate::exceptions::http_exception::HttpException;
use crate::validation::valid_json::ValidJson;

/// `POST /v1/activity`, where the plugin's hook reports every session's activity, with the
/// office's key instead of a sign-in.
pub fn activity_controller() -> Router<OfficeState> {
    Router::new().route("/v1/activity", post(record_activity))
}

async fn record_activity(
    State(state): State<OfficeState>,
    ValidJson(activity): ValidJson<HookActivity>,
) -> Result<StatusCode, HttpException> {
    state.activity.record(&activity)?;

    Ok(StatusCode::ACCEPTED)
}
