use axum::extract::{Query, State};
use axum::http::StatusCode;
use axum::routing::{get, post};
use axum::{Json, Router};

use super::brief_answers::BriefAnswers;
use super::brief_edit::BriefEdit;
use super::brief_overview::BriefOverview;
use super::brief_query::BriefQuery;
use super::study_request::StudyRequest;
use crate::access::founder_desk_id::FounderDeskId;
use crate::access::superadmin_desk_id::SuperadminDeskId;
use crate::app::office_state::OfficeState;
use crate::exceptions::http_exception::HttpException;
use crate::validation::valid_json::ValidJson;

/// The repositories' company briefs on the page, under `/v1/brief`. Anyone signed in reads it. Only the superadmin
/// changes it, answers its questions and has the company studied, which uses the office's own Claude
/// plan for a long while.
pub fn brief_controller() -> Router<OfficeState> {
    Router::new()
        .route("/v1/brief", get(overview).put(edit))
        .route("/v1/brief/studies", post(start_study))
        .route("/v1/brief/studies/all", post(start_studies))
}

async fn overview(
    State(state): State<OfficeState>,
    Query(query): Query<BriefQuery>,
    _founder: FounderDeskId,
) -> Result<Json<BriefOverview>, HttpException> {
    Ok(Json(state.brief.overview(query.repository.as_deref())?))
}

async fn edit(
    State(state): State<OfficeState>,
    Query(query): Query<BriefQuery>,
    _superadmin: SuperadminDeskId,
    ValidJson(edit): ValidJson<BriefEdit>,
) -> Result<Json<BriefOverview>, HttpException> {
    Ok(Json(state.brief.edit(query.repository.as_deref(), edit)?))
}

async fn start_study(
    State(state): State<OfficeState>,
    Query(query): Query<BriefQuery>,
    _superadmin: SuperadminDeskId,
    ValidJson(answers): ValidJson<BriefAnswers>,
) -> Result<(StatusCode, Json<BriefOverview>), HttpException> {
    let overview = state.brief.start_study(query.repository.as_deref(), answers)?;

    Ok((StatusCode::ACCEPTED, Json(overview)))
}

async fn start_studies(
    State(state): State<OfficeState>,
    Query(query): Query<BriefQuery>,
    _superadmin: SuperadminDeskId,
    ValidJson(request): ValidJson<StudyRequest>,
) -> Result<(StatusCode, Json<BriefOverview>), HttpException> {
    let overview = state.brief.start_studies(query.repository.as_deref(), request.scope)?;

    Ok((StatusCode::ACCEPTED, Json(overview)))
}
