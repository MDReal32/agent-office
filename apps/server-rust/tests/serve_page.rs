use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use agent_office::app::build_office_router::build_office_router;
use agent_office::app::office_state::OfficeState;
use agent_office::database::migrate_database::migrate_database;
use agent_office::page::page_source::PageSource;
use agent_office::settings::environment::Environment;
use agent_office::settings::resolve_office_settings::resolve_office_settings;
use agent_office::settings::saved_settings::SavedSettings;
use agent_office::workspace::load_office_config::load_office_config;
use axum::Router;
use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use http_body_util::BodyExt;
use rusqlite::Connection;
use tower::ServiceExt;

const TEST_WORKSPACE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/src/testing/workspace");
const PAGE_HTML: &str = "<!doctype html><title>Agent office</title><div id=\"root\"></div>";
const PAGE_SCRIPT: &str = "console.info('office');";
const OFFICE_HOST: &str = "localhost:3500";

fn create_router() -> (Router, tempfile::TempDir) {
    let page = tempfile::tempdir().unwrap();
    std::fs::create_dir(page.path().join("assets")).unwrap();
    std::fs::write(page.path().join("index.html"), PAGE_HTML).unwrap();
    std::fs::write(page.path().join("assets/index.js"), PAGE_SCRIPT).unwrap();
    let workspace_root = PathBuf::from(TEST_WORKSPACE);
    let mut connection = Connection::open_in_memory().unwrap();
    migrate_database(&mut connection).unwrap();
    let state = OfficeState {
        config: Arc::new(load_office_config(&workspace_root).unwrap()),
        settings: Arc::new(resolve_office_settings(&SavedSettings::new(), &Environment::new()).unwrap()),
        workspace_root: Arc::new(workspace_root),
        database: Arc::new(Mutex::new(connection)),
    };
    let router = build_office_router(state, Some(PageSource::Directory(page.path().to_path_buf())));

    (router, page)
}

async fn get(router: &Router, path: &str, host: &str) -> (StatusCode, String) {
    let request = Request::get(path)
        .header(header::HOST, host)
        .body(Body::empty())
        .unwrap();
    let response = router.clone().oneshot(request).await.unwrap();
    let status = response.status();
    let body = response.into_body().collect().await.unwrap().to_bytes();

    (status, String::from_utf8_lossy(&body).into_owned())
}

#[tokio::test]
async fn serves_the_page_at_the_root_without_a_sign_in() {
    let (router, _page) = create_router();

    assert_eq!(
        get(&router, "/", OFFICE_HOST).await,
        (StatusCode::OK, PAGE_HTML.to_owned())
    );
}

#[tokio::test]
async fn serves_the_page_files() {
    let (router, _page) = create_router();

    assert_eq!(
        get(&router, "/assets/index.js", OFFICE_HOST).await,
        (StatusCode::OK, PAGE_SCRIPT.to_owned())
    );
}

#[tokio::test]
async fn answers_the_page_own_routes_such_as_the_github_callback_with_the_page() {
    let (router, _page) = create_router();

    assert_eq!(
        get(&router, "/ooauth2/callback/github?code=x&state=y", OFFICE_HOST).await,
        (StatusCode::OK, PAGE_HTML.to_owned())
    );
}

#[tokio::test]
async fn leaves_unknown_api_routes_to_nest_style_404s() {
    let (router, _page) = create_router();

    let (status, body) = get(&router, "/api/office/v1/no-such-route", OFFICE_HOST).await;

    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(
        body,
        r#"{"message":"Cannot GET /api/office/v1/no-such-route","error":"Not Found","statusCode":404}"#
    );
}

#[tokio::test]
async fn refuses_the_page_for_a_host_that_is_not_loopback() {
    let (router, _page) = create_router();

    assert_eq!(
        get(&router, "/", "attacker.example:3500").await.0,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        get(&router, "/assets/index.js", "attacker.example:3500").await.0,
        StatusCode::FORBIDDEN
    );
}

#[tokio::test]
async fn refuses_a_path_that_leads_out_of_the_page() {
    let (router, _page) = create_router();

    let (status, body) = get(&router, "/../Cargo.toml", OFFICE_HOST).await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(body, PAGE_HTML);
}

#[tokio::test]
async fn sends_the_request_id_and_the_security_headers() {
    let (router, _page) = create_router();
    let request = Request::get("/")
        .header(header::HOST, OFFICE_HOST)
        .header("x-request-id", "caller-request-1")
        .body(Body::empty())
        .unwrap();

    let response = router.oneshot(request).await.unwrap();

    let headers = response.headers();
    assert_eq!(headers["x-request-id"], "caller-request-1");
    assert_eq!(headers["x-frame-options"], "DENY");
    assert_eq!(headers["x-content-type-options"], "nosniff");
    assert!(headers["x-response-time"].to_str().unwrap().ends_with("ms"));
}
