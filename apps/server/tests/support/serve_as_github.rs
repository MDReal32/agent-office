use std::sync::{Arc, Mutex};

use axum::extract::Path;
use axum::http::{HeaderMap, StatusCode, header};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde_json::{Value, json};

use super::fake_github_call::FakeGithubCall;

/// Answers as GitHub does: `member-code` belongs to a member of the office's organization signed in
/// to GitHub as `octocat`, `second-member-code` to another member, `hubot`, `outsider-code` to
/// someone outside it, and any other code is one GitHub refuses.
pub fn serve_as_github(calls: Arc<Mutex<Vec<FakeGithubCall>>>) -> Router {
    let token_calls = calls.clone();
    let user_calls = calls.clone();
    let membership_calls = calls;

    Router::new()
        .route(
            "/login/oauth/access_token",
            post(move |Json(body): Json<Value>| async move {
                token_calls.lock().unwrap().push(FakeGithubCall {
                    path: "/login/oauth/access_token".to_owned(),
                    body: Some(body.clone()),
                });
                let access_token = match body["code"].as_str() {
                    Some("member-code") => Some("ghu_member"),
                    Some("second-member-code") => Some("ghu_second_member"),
                    Some("outsider-code") => Some("ghu_outsider"),
                    _ => None,
                };
                Json(access_token.map_or_else(
                    || json!({ "error": "bad_verification_code" }),
                    |token| json!({ "access_token": token }),
                ))
            }),
        )
        .route(
            "/user",
            get(move |headers: HeaderMap| async move {
                user_calls.lock().unwrap().push(FakeGithubCall {
                    path: "/user".to_owned(),
                    body: None,
                });
                let login = match headers[header::AUTHORIZATION].to_str().unwrap() {
                    "Bearer ghu_member" => "octocat",
                    "Bearer ghu_second_member" => "hubot",
                    _ => return (StatusCode::UNAUTHORIZED, Json(json!({ "message": "Bad credentials" }))),
                };
                (StatusCode::OK, Json(json!({ "id": 583231, "login": login })))
            }),
        )
        .route(
            "/user/memberships/orgs/{org}",
            get(move |Path(org): Path<String>, headers: HeaderMap| async move {
                membership_calls.lock().unwrap().push(FakeGithubCall {
                    path: format!("/user/memberships/orgs/{org}"),
                    body: None,
                });
                match headers[header::AUTHORIZATION].to_str().unwrap() {
                    "Bearer ghu_member" | "Bearer ghu_second_member" => {
                        (StatusCode::OK, Json(json!({ "state": "active" })))
                    }
                    "Bearer ghu_outsider" => (StatusCode::NOT_FOUND, Json(json!({ "message": "Not Found" }))),
                    _ => (StatusCode::UNAUTHORIZED, Json(json!({ "message": "Bad credentials" }))),
                }
            }),
        )
}
