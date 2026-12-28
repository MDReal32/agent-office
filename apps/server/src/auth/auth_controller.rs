use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::routing::post;
use axum::{Json, Router};

use super::github_sign_in_start::GithubSignInStart;
use super::github_token_dto::GithubTokenDto;
use super::office_session::OfficeSession;
use crate::app::office_state::OfficeState;
use crate::exceptions::http_exception::HttpException;
use crate::validation::valid_json::ValidJson;

/// `POST /v1/auth/github/sign-ins` and `POST /v1/auth/github/token`, which need no sign-in.
pub fn auth_controller() -> Router<OfficeState> {
    Router::new()
        .route("/v1/auth/github/sign-ins", post(start_github_sign_in))
        .route("/v1/auth/github/token", post(github_token))
}

async fn start_github_sign_in(
    State(state): State<OfficeState>,
    headers: HeaderMap,
) -> Result<(StatusCode, Json<GithubSignInStart>), HttpException> {
    Ok((StatusCode::CREATED, Json(state.auth.start_github_sign_in(&headers)?)))
}

async fn github_token(
    State(state): State<OfficeState>,
    ValidJson(dto): ValidJson<GithubTokenDto>,
) -> Result<Json<OfficeSession>, HttpException> {
    Ok(Json(state.auth.finish_github_sign_in(&dto).await?))
}
