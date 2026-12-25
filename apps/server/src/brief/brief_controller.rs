use axum::extract::State;
use axum::http::StatusCode;
use axum::routing::{get, post};
use axum::{Json, Router};

use super::brief_answers::BriefAnswers;
use super::brief_edit::BriefEdit;
use super::brief_overview::BriefOverview;
use crate::access::founder_desk_id::FounderDeskId;
use crate::access::superadmin_desk_id::SuperadminDeskId;
use crate::app::office_state::OfficeState;
use crate::exceptions::http_exception::HttpException;
use crate::validation::valid_json::ValidJson;

/// The company brief on the page, under `/v1/brief`. Anyone signed in reads it. Only the superadmin
/// changes it, answers its questions and has the company studied, which uses the office's own Claude
/// plan for a long while.
pub fn brief_controller() -> Router<OfficeState> {
    Router::new()
        .route("/v1/brief", get(overview).put(edit))
        .route("/v1/brief/studies", post(start_study))
}

async fn overview(
    State(state): State<OfficeState>,
    _founder: FounderDeskId,
) -> Result<Json<BriefOverview>, HttpException> {
    Ok(Json(state.brief.overview()?))
}

async fn edit(
    State(state): State<OfficeState>,
    _superadmin: SuperadminDeskId,
    ValidJson(edit): ValidJson<BriefEdit>,
) -> Result<Json<BriefOverview>, HttpException> {
    Ok(Json(state.brief.edit(edit)?))
}

async fn start_study(
    State(state): State<OfficeState>,
    _superadmin: SuperadminDeskId,
    ValidJson(answers): ValidJson<BriefAnswers>,
) -> Result<(StatusCode, Json<BriefOverview>), HttpException> {
    Ok((StatusCode::ACCEPTED, Json(state.brief.start_study(answers)?)))
}
