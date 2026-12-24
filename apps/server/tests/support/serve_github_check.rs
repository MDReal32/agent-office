use agent_office::github::github_endpoints::GithubEndpoints;
use axum::routing::post;
use axum::{Json, Router};
use serde_json::{Value, json};
use tokio::net::TcpListener;

/// Stands in for GitHub's check of an App's client ID and secret: it knows only `Iv1.right` with
/// `right-secret`, and is out of order for `Iv1.down`.
pub async fn serve_github_check() -> GithubEndpoints {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let router = Router::new().route(
        "/login/oauth/access_token",
        post(|Json(body): Json<Value>| async move {
            let pair = (body["client_id"].as_str(), body["client_secret"].as_str());
            Json(match pair {
                (Some("Iv1.right"), Some("right-secret")) => json!({ "error": "bad_verification_code" }),
                (Some("Iv1.down"), _) => json!({}),
                _ => json!({ "error": "incorrect_client_credentials" }),
            })
        }),
    );
    tokio::spawn(async move { axum::serve(listener, router).await });

    GithubEndpoints {
        authorize_url: format!("{url}/login/oauth/authorize"),
        access_token_url: format!("{url}/login/oauth/access_token"),
        api_url: url,
    }
}
