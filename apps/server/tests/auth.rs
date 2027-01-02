mod support;

use std::sync::Arc;

use agent_office::auth::auth_service::AuthService;
use agent_office::auth::build_code_challenge::build_code_challenge;
use agent_office::auth::github_sign_ins_service::GithubSignInsService;
use agent_office::auth::github_token_dto::GithubTokenDto;
use agent_office::github::entrance::Entrance;
use agent_office::github::github_app::GithubApp;
use agent_office::github::github_endpoints::GithubEndpoints;
use agent_office::github::github_service::GithubService;
use axum::body::Body;
use axum::http::{HeaderMap, Method, Request, StatusCode, header};
use axum::response::IntoResponse;
use serde_json::json;
use support::constants::{API, FOREIGN_HOST, OFFICE_HOST};
use support::fake_github::FakeGithub;
use support::test_office::TestOffice;
use url::Url;

async fn start_office() -> (TestOffice, FakeGithub) {
    let github = FakeGithub::start().await;

    (TestOffice::start(github.endpoints()), github)
}

fn bearer(session: &serde_json::Value) -> String {
    format!("Bearer {}", session["accessToken"].as_str().unwrap())
}

#[tokio::test]
async fn refuses_a_request_without_a_sign_in() {
    let (office, _github) = start_office().await;

    let response = office.get(&format!("{API}/floor-plan"), None).await;

    assert_eq!(response.status, StatusCode::UNAUTHORIZED);
    assert_eq!(
        response.body,
        json!({ "message": "sign in to enter the office", "error": "Unauthorized", "statusCode": 401 })
    );
}

#[tokio::test]
async fn refuses_an_access_token_it_never_issued() {
    let (office, _github) = start_office().await;

    let response = office
        .get(&format!("{API}/floor-plan"), Some("Bearer forged-token"))
        .await;

    assert_eq!(response.status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn lets_a_signed_in_request_through_to_nest_style_404s_for_unknown_routes() {
    let (office, _github) = start_office().await;
    let session = office.sign_in("member-code").await;

    let response = office
        .get(&format!("{API}/no-such-route"), Some(&bearer(&session)))
        .await;

    assert_eq!(response.status, StatusCode::NOT_FOUND);
    assert_eq!(
        response.text,
        r#"{"message":"Cannot GET /api/office/v1/no-such-route","error":"Not Found","statusCode":404}"#
    );
}

#[tokio::test]
async fn makes_the_first_member_to_sign_in_the_superadmin_and_nobody_after_them() {
    let (office, _github) = start_office().await;

    assert_eq!(office.sign_in("member-code").await["superadmin"], true);
    assert_eq!(office.sign_in("second-member-code").await["superadmin"], false);
    assert_eq!(office.sign_in("member-code").await["superadmin"], true);
}

#[tokio::test]
async fn has_no_password_sign_in() {
    let (office, _github) = start_office().await;

    let response = office
        .post_json(
            &format!("{API}/auth/token"),
            &json!({ "email": "root@example.test", "password": "a-password" }),
            OFFICE_HOST,
        )
        .await;

    assert_eq!(response.status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn comes_back_to_the_address_the_page_was_opened_at() {
    let (office, github) = start_office().await;
    let request = Request::builder()
        .method(Method::POST)
        .uri(format!("{API}/auth/github/sign-ins"))
        .header(header::HOST, "127.0.0.1:3500")
        .header(header::ORIGIN, "http://127.0.0.1:3500")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from("{}"))
        .unwrap();

    let started = office.send(request).await;
    let state = started.body["state"].as_str().unwrap();
    office.finish_github_sign_in("member-code", state).await;

    let expected = "http://127.0.0.1:3500/ooauth2/callback/github";
    let url = Url::parse(started.body["url"].as_str().unwrap()).unwrap();
    assert!(
        url.query_pairs()
            .any(|(name, value)| name == "redirect_uri" && value == expected)
    );
    assert_eq!(github.calls()[0].body.as_ref().unwrap()["redirect_uri"], expected);
}

#[tokio::test]
async fn sends_github_a_pkce_challenge_and_comes_back_to_the_office_own_page() {
    let (office, github) = start_office().await;
    let started = office
        .post_json(&format!("{API}/auth/github/sign-ins"), &json!({}), OFFICE_HOST)
        .await;
    assert_eq!(started.status, StatusCode::CREATED);
    let state = started.body["state"].as_str().unwrap();
    let url = Url::parse(started.body["url"].as_str().unwrap()).unwrap();
    let query = |name: &str| {
        url.query_pairs()
            .find(|(key, _)| key == name)
            .map(|(_, value)| value.into_owned())
    };

    assert_eq!(
        format!("{}{}", url.origin().ascii_serialization(), url.path()),
        "https://github.com/login/oauth/authorize"
    );
    assert_eq!(
        query("redirect_uri").as_deref(),
        Some("http://localhost:3500/ooauth2/callback/github")
    );
    assert_eq!(query("state").as_deref(), Some(state));
    assert_eq!(query("code_challenge_method").as_deref(), Some("S256"));

    office.finish_github_sign_in("member-code", state).await;
    let exchange = github.calls()[0].body.clone().unwrap();
    let code_verifier = exchange["code_verifier"].as_str().unwrap();
    assert_eq!(query("code_challenge"), Some(build_code_challenge(code_verifier)));
}

#[tokio::test]
async fn lets_a_member_of_the_workspace_organization_in_with_a_state_that_works_once() {
    let (office, github) = start_office().await;
    let state = office.start_github_sign_in().await;

    let response = office.finish_github_sign_in("member-code", &state).await;

    assert_eq!(response.status, StatusCode::OK);
    assert_eq!(response.body["expiresIn"], 43200);
    let floor_plan = office
        .get(&format!("{API}/floor-plan"), Some(&bearer(&response.body)))
        .await;
    assert_eq!(floor_plan.status, StatusCode::OK);
    let calls = github.calls();
    let exchange = calls[0].body.clone().unwrap();
    assert_eq!(exchange["code"], "member-code");
    assert!(exchange["code_verifier"].is_string());
    assert_eq!(calls[1].path, "/user/memberships/orgs/example-org");
    assert_eq!(
        office.finish_github_sign_in("member-code", &state).await.status,
        StatusCode::UNAUTHORIZED
    );
}

#[tokio::test]
async fn refuses_a_github_account_outside_the_organization() {
    let (office, _github) = start_office().await;
    let state = office.start_github_sign_in().await;

    let response = office.finish_github_sign_in("outsider-code", &state).await;

    assert_eq!(response.status, StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn refuses_a_state_it_never_handed_out_without_asking_github() {
    let (office, github) = start_office().await;

    let response = office.finish_github_sign_in("member-code", "made-up-state").await;

    assert_eq!(response.status, StatusCode::UNAUTHORIZED);
    assert!(github.calls().is_empty());
}

#[tokio::test]
async fn refuses_a_code_github_does_not_accept() {
    let (office, _github) = start_office().await;
    let state = office.start_github_sign_in().await;

    let response = office.finish_github_sign_in("used-code", &state).await;

    assert_eq!(response.status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn refuses_an_empty_code() {
    let (office, _github) = start_office().await;
    let state = office.start_github_sign_in().await;

    let response = office.finish_github_sign_in("", &state).await;

    assert_eq!(response.status, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn answers_502_when_github_cannot_be_reached() {
    let closed = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let address = closed.local_addr().unwrap();
    drop(closed);
    let office = TestOffice::start(GithubEndpoints {
        authorize_url: "https://github.com/login/oauth/authorize".to_owned(),
        access_token_url: format!("http://{address}/login/oauth/access_token"),
        api_url: format!("http://{address}"),
    });
    let state = office.start_github_sign_in().await;

    let response = office.finish_github_sign_in("member-code", &state).await;

    assert_eq!(response.status, StatusCode::BAD_GATEWAY);
}

#[tokio::test]
async fn refuses_signing_in_for_a_host_that_is_not_loopback() {
    let (office, _github) = start_office().await;

    let response = office
        .post_json(&format!("{API}/auth/github/sign-ins"), &json!({}), FOREIGN_HOST)
        .await;

    assert_eq!(response.status, StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn starts_a_sign_in_for_its_own_page_and_not_for_one_of_another_site() {
    let (office, _github) = start_office().await;
    let start_from = |origin: &'static str| {
        Request::post(format!("{API}/auth/github/sign-ins"))
            .header(header::HOST, OFFICE_HOST)
            .header(header::ORIGIN, origin)
            .header(header::CONTENT_TYPE, "text/plain")
            .body(Body::empty())
            .unwrap()
    };

    assert_eq!(
        office.send(start_from("http://evil.example")).await.status,
        StatusCode::FORBIDDEN
    );
    assert_eq!(office.send(start_from("null")).await.status, StatusCode::FORBIDDEN);
    assert_eq!(
        office.send(start_from("http://localhost:3000")).await.status,
        StatusCode::CREATED
    );
}

#[tokio::test]
async fn refuses_a_request_for_a_host_that_is_not_loopback_even_with_a_sign_in() {
    let (office, _github) = start_office().await;
    let session = office.sign_in("member-code").await;

    let response = office
        .get_from(&format!("{API}/floor-plan"), FOREIGN_HOST, Some(&bearer(&session)))
        .await;

    assert_eq!(response.status, StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn keeps_everyone_signed_in_and_the_superadmin_across_a_restart() {
    let github = FakeGithub::start().await;
    let directory = tempfile::tempdir().unwrap();
    let database_file = directory.path().join("agent-office.db");
    let session = TestOffice::start_over_file(&database_file, github.endpoints())
        .sign_in("member-code")
        .await;

    let restarted = TestOffice::start_over_file(&database_file, github.endpoints());

    let response = restarted
        .get(&format!("{API}/floor-plan"), Some(&bearer(&session)))
        .await;
    assert_eq!(response.status, StatusCode::OK);
    assert_eq!(session["superadmin"], true);
    assert_eq!(restarted.sign_in("second-member-code").await["superadmin"], false);
}

#[tokio::test]
async fn lets_only_the_owner_into_an_office_home_whatever_organization_others_are_in() {
    let (office, github) = start_office().await;
    let auth = AuthService {
        access_tokens: office.state.access_tokens.clone(),
        github_sign_ins: Arc::new(GithubSignInsService::default()),
        github: Arc::new(GithubService::with_endpoints(github.endpoints()).unwrap()),
        superadmin: office.state.superadmin.clone(),
        github_app: Some(GithubApp {
            entrance: Entrance::Owner("Octocat".to_owned()),
            client_id: "Iv1.test-app".to_owned(),
            client_secret: "test-app-secret".to_owned(),
            redirect_uri: "http://localhost:3500/ooauth2/callback/github".to_owned(),
        }),
    };
    let sign_in = async |code: &str| {
        let state = auth.start_github_sign_in(&HeaderMap::new()).unwrap().state;
        let code = code.to_owned();
        auth.finish_github_sign_in(&GithubTokenDto { code, state }).await
    };

    let other = sign_in("second-member-code").await.unwrap_err();
    let owner = sign_in("member-code").await.unwrap();

    assert_eq!(other.into_response().status(), StatusCode::FORBIDDEN);
    assert!(owner.superadmin);
    assert!(github.calls().iter().all(|call| !call.path.contains("memberships")));
}
