use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use agent_office::app::build_office_router::build_office_router;
use agent_office::app::build_office_state::build_office_state;
use agent_office::app::office_state::OfficeState;
use agent_office::app::office_state_sources::OfficeStateSources;
use agent_office::app::start_office_tasks::start_office_tasks;
use agent_office::database::migrate_database::migrate_database;
use agent_office::database::office_database::OfficeDatabase;
use agent_office::database::open_office_database::open_office_database;
use agent_office::events::office_event_bus::OfficeEventBus;
use agent_office::github::build_github_endpoints::build_github_endpoints;
use agent_office::github::constants::GITHUB_COM_HOST;
use agent_office::github::github_endpoints::GithubEndpoints;
use agent_office::github::github_service::GithubService;
use agent_office::page::page_source::PageSource;
use agent_office::settings::environment::Environment;
use agent_office::settings::resolve_office_settings::resolve_office_settings;
use agent_office::settings::saved_settings::SavedSettings;
use agent_office::work::clock::Clock;
use agent_office::workspace::load_office_config::load_office_config;
use agent_office::workspace::office_layout::OfficeLayout;
use axum::Router;
use axum::body::Body;
use axum::http::{Method, Request, header};
use axum::response::Response;
use http_body_util::BodyExt;
use rusqlite::Connection;
use serde_json::{Value, json};
use tempfile::TempDir;
use tower::ServiceExt;

use super::constants::{API, OFFICE_HOST, TEST_WORKSPACE};
use super::fake_claude::FakeClaude;
use super::fake_programs::FakePrograms;
use super::office_response::OfficeResponse;

/// The office over the test workspace, signing people in with the given GitHub, as a router the
/// tests send requests to.
#[derive(Debug, Clone)]
pub struct TestOffice {
    router: Router,
    pub state: OfficeState,
    pub claude: FakeClaude,
    pub programs: FakePrograms,
    _claude_config: Arc<TempDir>,
}

impl TestOffice {
    pub fn start(github: GithubEndpoints) -> Self {
        let mut connection = Connection::open_in_memory().unwrap();
        migrate_database(&mut connection).unwrap();

        Self::start_with(
            PathBuf::from(TEST_WORKSPACE),
            Arc::new(Mutex::new(connection)),
            github,
            None,
        )
    }

    /// The office over another workspace, such as a copy a test may change.
    pub fn start_in_workspace(workspace_root: &Path, github: GithubEndpoints) -> Self {
        let mut connection = Connection::open_in_memory().unwrap();
        migrate_database(&mut connection).unwrap();

        Self::start_with(
            workspace_root.to_path_buf(),
            Arc::new(Mutex::new(connection)),
            github,
            None,
        )
    }

    /// The office over a database file, as it runs, so a test can start it again over the same file.
    pub fn start_over_file(database_file: &Path, github: GithubEndpoints) -> Self {
        Self::start_with(
            PathBuf::from(TEST_WORKSPACE),
            open_office_database(database_file).unwrap(),
            github,
            None,
        )
    }

    pub fn start_with(
        workspace_root: PathBuf,
        database: OfficeDatabase,
        github: GithubEndpoints,
        page: Option<PageSource>,
    ) -> Self {
        Self::start_at(OfficeLayout::of_workspace(&workspace_root), database, github, page)
    }

    /// The office of a home, which holds its repositories in `repos/`.
    pub fn start_in_home(home: &Path, github: GithubEndpoints) -> Self {
        let mut connection = Connection::open_in_memory().unwrap();
        migrate_database(&mut connection).unwrap();

        Self::start_at(
            OfficeLayout::of_home(home, None),
            Arc::new(Mutex::new(connection)),
            github,
            None,
        )
    }

    fn start_at(
        layout: OfficeLayout,
        database: OfficeDatabase,
        github: GithubEndpoints,
        page: Option<PageSource>,
    ) -> Self {
        let claude_config = tempfile::tempdir().unwrap();
        let environment = Environment::from([
            (
                "CLAUDE_CONFIG_DIR".to_owned(),
                claude_config.path().to_string_lossy().into_owned(),
            ),
            ("AGENT_OFFICE_GITHUB_CLIENT_ID".to_owned(), "Iv1.test-app".to_owned()),
            (
                "AGENT_OFFICE_GITHUB_CLIENT_SECRET".to_owned(),
                "test-app-secret".to_owned(),
            ),
        ]);
        let claude = FakeClaude::default();
        let programs = FakePrograms::default();
        let state = build_office_state(OfficeStateSources {
            config: load_office_config(&layout.config_file).unwrap(),
            settings: resolve_office_settings(&SavedSettings::new(), &environment).unwrap(),
            layout,
            database,
            github: GithubService::with_endpoints(github).unwrap(),
            environment,
            time_zone: Some("Asia/Baku".to_owned()),
            claude: claude.starter(),
            programs: programs.runner(),
            work_directory: claude_config.path().join("work"),
            clock: Clock::default(),
        })
        .unwrap();

        start_office_tasks(&state).unwrap();

        Self {
            router: build_office_router(state.clone(), page),
            state,
            claude,
            programs,
            _claude_config: Arc::new(claude_config),
        }
    }

    pub fn router(&self) -> Router {
        self.router.clone()
    }

    pub fn events(&self) -> Arc<OfficeEventBus> {
        self.state.events.clone()
    }

    /// A request with a sign-in and, when given, a JSON body.
    pub async fn request(
        &self,
        method: Method,
        path: &str,
        authorization: &str,
        body: Option<&Value>,
    ) -> OfficeResponse {
        let request = Request::builder()
            .method(method)
            .uri(path)
            .header(header::HOST, OFFICE_HOST)
            .header(header::AUTHORIZATION, authorization)
            .header(header::CONTENT_TYPE, "application/json")
            .body(body.map_or_else(Body::empty, |body| Body::from(body.to_string())))
            .unwrap();

        self.send(request).await
    }

    pub async fn send_raw(&self, request: Request<Body>) -> Response {
        self.router.clone().oneshot(request).await.unwrap()
    }

    pub async fn send(&self, request: Request<Body>) -> OfficeResponse {
        let response = self.send_raw(request).await;
        let status = response.status();
        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        let text = String::from_utf8_lossy(&bytes).into_owned();
        let body = serde_json::from_str(&text).unwrap_or(Value::Null);

        OfficeResponse { status, text, body }
    }

    /// The office serving the page from `page_directory`, with GitHub never asked.
    pub fn start_serving_page(page_directory: PathBuf) -> Self {
        let mut connection = Connection::open_in_memory().unwrap();
        migrate_database(&mut connection).unwrap();

        Self::start_with(
            PathBuf::from(TEST_WORKSPACE),
            Arc::new(Mutex::new(connection)),
            build_github_endpoints(GITHUB_COM_HOST),
            Some(PageSource::Directory(page_directory)),
        )
    }

    pub async fn get(&self, path: &str, authorization: Option<&str>) -> OfficeResponse {
        self.get_from(path, OFFICE_HOST, authorization).await
    }

    pub async fn get_from(&self, path: &str, host: &str, authorization: Option<&str>) -> OfficeResponse {
        let mut request = Request::get(path).header(header::HOST, host);
        if let Some(authorization) = authorization {
            request = request.header(header::AUTHORIZATION, authorization);
        }

        self.send(request.body(Body::empty()).unwrap()).await
    }

    pub async fn post_json(&self, path: &str, body: &Value, host: &str) -> OfficeResponse {
        let request = Request::builder()
            .method(Method::POST)
            .uri(path)
            .header(header::HOST, host)
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(body.to_string()))
            .unwrap();

        self.send(request).await
    }

    /// Starts a GitHub sign-in, and answers its state.
    pub async fn start_github_sign_in(&self) -> String {
        let response = self
            .post_json(&format!("{API}/auth/github/sign-ins"), &json!({}), OFFICE_HOST)
            .await;
        assert_eq!(response.status, 201, "{}", response.body);

        response.body["state"].as_str().unwrap().to_owned()
    }

    pub async fn finish_github_sign_in(&self, code: &str, state: &str) -> OfficeResponse {
        self.post_json(
            &format!("{API}/auth/github/token"),
            &json!({ "code": code, "state": state }),
            OFFICE_HOST,
        )
        .await
    }

    /// Signs in with `code` from start to end, and answers the session.
    pub async fn sign_in(&self, code: &str) -> Value {
        let state = self.start_github_sign_in().await;
        let response = self.finish_github_sign_in(code, &state).await;
        assert_eq!(response.status, 200, "{}", response.body);

        response.body
    }
}
