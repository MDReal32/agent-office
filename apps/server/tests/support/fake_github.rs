use std::sync::{Arc, Mutex};

use agent_office::github::build_github_endpoints::build_github_endpoints;
use agent_office::github::constants::GITHUB_COM_HOST;
use agent_office::github::github_endpoints::GithubEndpoints;
use tokio::net::TcpListener;

use super::fake_github_call::FakeGithubCall;
use super::serve_as_github::serve_as_github;

/// GitHub's stand-in, served on a free loopback port for as long as the test runs.
#[derive(Debug, Clone)]
pub struct FakeGithub {
    url: String,
    calls: Arc<Mutex<Vec<FakeGithubCall>>>,
}

impl FakeGithub {
    pub async fn start() -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        let calls = Arc::new(Mutex::new(Vec::new()));
        let router = serve_as_github(calls.clone());
        tokio::spawn(async move { axum::serve(listener, router).await.unwrap() });

        Self { url, calls }
    }

    /// github.com's sign-in page, which the office only links to, and this stand-in for the rest.
    pub fn endpoints(&self) -> GithubEndpoints {
        GithubEndpoints {
            authorize_url: build_github_endpoints(GITHUB_COM_HOST).authorize_url,
            access_token_url: format!("{}/login/oauth/access_token", self.url),
            api_url: self.url.clone(),
        }
    }

    pub fn calls(&self) -> Vec<FakeGithubCall> {
        self.calls.lock().unwrap().clone()
    }

    pub fn forget_calls(&self) {
        self.calls.lock().unwrap().clear();
    }
}
