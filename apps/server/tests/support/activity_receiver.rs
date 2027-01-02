use axum::extract::State;
use axum::http::{HeaderMap, StatusCode, header};
use axum::routing::post;
use axum::{Json, Router};
use serde_json::Value;
use tokio::net::TcpListener;
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};

use super::constants::{API, HOOK_KEY};

/// Stands in for an open office, and keeps the activities reported to it with `HOOK_KEY`.
pub struct ActivityReceiver {
    pub url: String,
    activities: UnboundedReceiver<Value>,
}

impl ActivityReceiver {
    pub async fn start() -> Self {
        let (sender, activities) = unbounded_channel();
        let router = Router::new()
            .route(&format!("{API}/activity"), post(keep_activity))
            .with_state(sender);
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        tokio::spawn(async move { axum::serve(listener, router).await.unwrap() });

        Self { url, activities }
    }

    /// What was reported since the last call.
    pub fn received(&mut self) -> Vec<Value> {
        std::iter::from_fn(|| self.activities.try_recv().ok()).collect()
    }
}

async fn keep_activity(
    State(sender): State<UnboundedSender<Value>>,
    headers: HeaderMap,
    Json(activity): Json<Value>,
) -> StatusCode {
    if headers
        .get(header::AUTHORIZATION)
        .is_none_or(|shown| shown != format!("Bearer {HOOK_KEY}").as_str())
    {
        return StatusCode::UNAUTHORIZED;
    }
    sender.send(activity).unwrap();

    StatusCode::ACCEPTED
}
