use axum::Json;
use axum::Router;
use axum::body::{Body, to_bytes};
use axum::extract::{Request, State};
use axum::http::{Method, StatusCode, header};
use axum::response::{IntoResponse, Response};
use serde_json::{Value, json};
use tokio::net::TcpListener;

use crate::support::fake_discord::FakeDiscord;

/// How many channels Discord lets one category hold.
pub const CATEGORY_LIMIT: usize = 50;

/// What Discord says of a move into a category that holds that many.
pub const CATEGORY_IS_FULL: &str = "Maximum number of channels in category reached (50)";

/// Puts a door in front of the stand-in for Discord that keeps Discord's limit of channels in a
/// category, which the stand-in doesn't know. A move into a category that holds 50 channels is
/// answered there as Discord answers it, and everything else is passed on. The answer is the same
/// stand-in with the door's address, for the bot to use.
pub async fn limit_categories(discord: &FakeDiscord) -> FakeDiscord {
    let door = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let mut limited = discord.clone();
    limited.address = format!("http://{}", door.local_addr().unwrap());
    let routes = Router::new().fallback(pass_on).with_state(discord.clone());
    tokio::spawn(async move { axum::serve(door, routes).await.unwrap() });

    limited
}

async fn pass_on(State(discord): State<FakeDiscord>, request: Request) -> Response {
    let (parts, body) = request.into_parts();
    let body = to_bytes(body, usize::MAX).await.unwrap();
    if is_move_into_full_category(&discord, &parts.method, parts.uri.path(), &body) {
        return refuse_full_category();
    }
    let path = parts.uri.path_and_query().map_or("/", |path| path.as_str());
    let mut asked = parts.headers;
    asked.remove(header::HOST);
    let answer = reqwest::Client::new()
        .request(parts.method, format!("{}{path}", discord.address))
        .headers(asked)
        .body(body)
        .send()
        .await
        .unwrap();

    let mut response = Response::new(Body::empty());
    *response.status_mut() = answer.status();
    let framing = [header::CONTENT_LENGTH, header::TRANSFER_ENCODING, header::CONNECTION];
    for (name, value) in answer.headers() {
        if !framing.contains(name) {
            response.headers_mut().insert(name.clone(), value.clone());
        }
    }
    *response.body_mut() = Body::from(answer.bytes().await.unwrap());

    response
}

fn is_move_into_full_category(discord: &FakeDiscord, method: &Method, path: &str, body: &[u8]) -> bool {
    let is_channel = path.strip_prefix("/channels/").is_some_and(|id| !id.contains('/'));
    if method != Method::PATCH || !is_channel {
        return false;
    }
    let wish: Value = serde_json::from_slice(body).unwrap_or_default();
    let Some(category) = wish["parent_id"].as_str() else {
        return false;
    };
    let server = discord.server();
    let held = server
        .channels
        .iter()
        .filter(|channel| channel["parent_id"] == category)
        .count();

    held >= CATEGORY_LIMIT
}

fn refuse_full_category() -> Response {
    let said = json!({
        "message": "Invalid Form Body",
        "code": 50035,
        "errors": {
            "parent_id": {
                "_errors": [{ "code": "CHANNEL_PARENT_MAX_CHANNELS", "message": CATEGORY_IS_FULL }]
            }
        }
    });

    (StatusCode::BAD_REQUEST, Json(said)).into_response()
}
