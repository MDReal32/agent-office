use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, patch, post};
use axum::{Json, Router};
use serde_json::{Value, json};

use super::fake_discord::{FakeDiscord, MANAGER_TOKEN};

pub const SERVER: &str = "7";
pub const COORDINATOR_ID: &str = "101";
pub const MANAGER_ID: &str = "102";

/// The owner's Discord server, with what is in it.
#[derive(Debug, Default)]
pub struct FakeServer {
    pub channels: Vec<Value>,
    pub roles: Vec<Value>,
    pub webhooks: Vec<Value>,
    pub threads: Vec<Value>,
    /// How many things were made or changed in it.
    pub changes: usize,
    /// Whether it refuses to make a role, as when something breaks in the middle.
    pub refuses_roles: bool,
    /// Whether the manager was let in.
    pub lacks_manager: bool,
}

pub fn server_routes() -> Router<FakeDiscord> {
    Router::new()
        .route("/users/@me", get(tell_bot))
        .route("/users/@me/guilds", get(list_servers))
        .route("/guilds/{id}", get(tell_server))
        .route("/guilds/{id}/channels", get(list_channels).post(make_channel))
        .route("/guilds/{id}/roles", get(list_roles).post(make_role))
        .route("/guilds/{id}/threads/active", get(list_threads))
        .route("/channels/{id}/threads", post(make_thread))
        .route("/channels/{id}", patch(change_channel))
        .route("/channels/{id}/webhooks", get(list_webhooks).post(make_webhook))
}

fn is_manager(headers: &HeaderMap) -> bool {
    headers["authorization"] == format!("Bot {MANAGER_TOKEN}")
}

fn answer(discord: &FakeDiscord, headers: &HeaderMap, work: impl FnOnce(&mut FakeServer) -> Response) -> Response {
    if let Some(refusal) = discord.refuse(headers) {
        return refusal;
    }

    work(&mut discord.server())
}

fn forbid() -> Response {
    (StatusCode::FORBIDDEN, Json(json!({ "message": "Missing Access" }))).into_response()
}

async fn tell_bot(State(discord): State<FakeDiscord>, headers: HeaderMap) -> Response {
    let id = if is_manager(&headers) {
        MANAGER_ID
    } else {
        COORDINATOR_ID
    };

    answer(&discord, &headers, |_| Json(json!({ "id": id })).into_response())
}

async fn list_servers(State(discord): State<FakeDiscord>, headers: HeaderMap) -> Response {
    answer(&discord, &headers, |_| {
        Json(json!([{ "id": SERVER, "permissions": "8" }])).into_response()
    })
}

async fn tell_server(State(discord): State<FakeDiscord>, Path(id): Path<String>, headers: HeaderMap) -> Response {
    answer(&discord, &headers, |server| {
        if id != SERVER || (server.lacks_manager && is_manager(&headers)) {
            return forbid();
        }
        Json(json!({ "id": id })).into_response()
    })
}

async fn list_channels(State(discord): State<FakeDiscord>, headers: HeaderMap) -> Response {
    answer(&discord, &headers, |server| {
        Json(server.channels.clone()).into_response()
    })
}

async fn list_roles(State(discord): State<FakeDiscord>, headers: HeaderMap) -> Response {
    answer(&discord, &headers, |server| Json(server.roles.clone()).into_response())
}

async fn list_webhooks(State(discord): State<FakeDiscord>, headers: HeaderMap) -> Response {
    answer(&discord, &headers, |server| {
        Json(server.webhooks.clone()).into_response()
    })
}

async fn list_threads(State(discord): State<FakeDiscord>, headers: HeaderMap) -> Response {
    let mut threads = discord.server().threads.clone();
    for thread in &mut threads {
        let last = discord.messages_in(thread["id"].as_str().unwrap()).pop();
        thread["last_message_id"] = last.map_or(Value::Null, |message| message["id"].clone());
    }

    answer(&discord, &headers, |_| {
        Json(json!({ "threads": threads, "members": [] })).into_response()
    })
}

async fn make_thread(
    State(discord): State<FakeDiscord>,
    Path(id): Path<String>,
    headers: HeaderMap,
    Json(mut body): Json<Value>,
) -> Response {
    assert!(is_manager(&headers), "only the manager makes threads");
    assert_eq!(body["type"], 11);
    let loses_answers = discord.has_lost_answers();
    let thread_id = discord.next_id();
    answer(&discord, &headers, |server| {
        body["id"] = json!(thread_id);
        body["parent_id"] = json!(id);
        server.threads.push(body.clone());
        if loses_answers {
            return StatusCode::BAD_GATEWAY.into_response();
        }
        Json(body).into_response()
    })
}

async fn make_channel(State(discord): State<FakeDiscord>, headers: HeaderMap, Json(mut body): Json<Value>) -> Response {
    assert!(is_manager(&headers), "only the manager makes channels");
    answer(&discord, &headers, |server| {
        server.changes += 1;
        body["id"] = json!(format!("70{}", server.changes));
        server.channels.push(body.clone());
        Json(body).into_response()
    })
}

async fn make_role(State(discord): State<FakeDiscord>, headers: HeaderMap, Json(mut body): Json<Value>) -> Response {
    assert!(is_manager(&headers), "only the manager makes roles");
    answer(&discord, &headers, |server| {
        if server.refuses_roles {
            return StatusCode::BAD_GATEWAY.into_response();
        }
        server.changes += 1;
        body["id"] = json!(format!("80{}", server.changes));
        server.roles.push(body.clone());
        Json(body).into_response()
    })
}

async fn make_webhook(State(discord): State<FakeDiscord>, headers: HeaderMap, Json(mut body): Json<Value>) -> Response {
    assert!(is_manager(&headers), "only the manager makes webhooks");
    answer(&discord, &headers, |server| {
        server.changes += 1;
        body["id"] = json!(format!("90{}", server.changes));
        body["token"] = json!("the-webhook-token");
        body["user"] = json!({ "id": MANAGER_ID });
        server.webhooks.push(body.clone());
        Json(body).into_response()
    })
}

async fn change_channel(
    State(discord): State<FakeDiscord>,
    Path(id): Path<String>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Response {
    answer(&discord, &headers, |server| {
        server.changes += 1;
        let channel = server
            .channels
            .iter_mut()
            .find(|channel| channel["id"] == id.as_str())
            .unwrap();
        for (name, value) in body.as_object().unwrap() {
            channel[name] = value.clone();
        }
        Json(channel.clone()).into_response()
    })
}
