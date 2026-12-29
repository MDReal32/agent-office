use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde_json::{Value, json};

use super::fake_discord::{FakeDiscord, unknown_channel};

pub const SERVER: &str = "7";
pub const SERVER_NAME: &str = "Example server";
pub const BOT_ID: &str = "101";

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
    /// Whether it refuses to move a channel into a category, as when the bot lacks the permission.
    pub refuses_moves: bool,
    /// Whether the bot was left out.
    pub lacks_bot: bool,
}

impl FakeServer {
    pub fn channel(&self, name: &str) -> &Value {
        self.channels.iter().find(|channel| channel["name"] == name).unwrap()
    }

    pub fn has_place(&self, id: &str) -> bool {
        self.channels.iter().chain(&self.threads).any(|place| place["id"] == id)
    }

    /// Opens a thread as a message in it does, and answers whether there is one.
    pub fn open_thread(&mut self, id: &str) -> bool {
        let thread = self.threads.iter_mut().find(|thread| thread["id"] == id);
        let Some(thread) = thread else {
            return false;
        };
        thread["thread_metadata"]["archived"] = json!(false);

        true
    }

    /// Puts a thread away, as Discord does after a while and as people can.
    pub fn archive_thread(&mut self, id: &str, at: &str) {
        let thread = self.threads.iter_mut().find(|thread| thread["id"] == id).unwrap();
        thread["thread_metadata"] = json!({ "archived": true, "archive_timestamp": at });
    }

    pub fn is_archived(&self, id: &str) -> bool {
        let thread = self.threads.iter().find(|thread| thread["id"] == id).unwrap();

        thread["thread_metadata"]["archived"] == true
    }

    /// The channel or thread of this id.
    fn place(&mut self, id: &str) -> Option<&mut Value> {
        self.channels
            .iter_mut()
            .chain(&mut self.threads)
            .find(|place| place["id"] == id)
    }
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
        .route("/channels/{id}", get(tell_channel).patch(change_channel))
        .route("/channels/{id}/webhooks", get(list_webhooks).post(make_webhook))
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
    answer(&discord, &headers, |_| Json(json!({ "id": BOT_ID })).into_response())
}

async fn list_servers(State(discord): State<FakeDiscord>, headers: HeaderMap) -> Response {
    answer(&discord, &headers, |_| {
        Json(json!([{ "id": SERVER, "permissions": "8" }])).into_response()
    })
}

async fn tell_server(State(discord): State<FakeDiscord>, Path(id): Path<String>, headers: HeaderMap) -> Response {
    answer(&discord, &headers, |server| {
        if id != SERVER || server.lacks_bot {
            return forbid();
        }
        Json(json!({ "id": id, "name": SERVER_NAME })).into_response()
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

async fn list_webhooks(State(discord): State<FakeDiscord>, Path(id): Path<String>, headers: HeaderMap) -> Response {
    answer(&discord, &headers, |server| {
        let mut webhooks = server.webhooks.clone();
        webhooks.retain(|webhook| webhook["channel_id"] == id);
        Json(webhooks).into_response()
    })
}

async fn list_threads(State(discord): State<FakeDiscord>, headers: HeaderMap) -> Response {
    let mut threads = discord.server().threads.clone();
    threads.retain(|thread| thread["thread_metadata"]["archived"] != true);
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
    let parent = discord.server().place(&id).cloned();
    let Some(parent) = parent else {
        return unknown_channel();
    };
    let loses_answers = discord.has_lost_answers();
    let thread_id = discord.next_id();
    assert_eq!(parent["type"], 15, "only a forum starts a thread without a message");
    let message = body["message"].take();
    let changes = json!({
        "id": thread_id,
        "author": { "id": BOT_ID, "bot": true, "username": "Coordinator" },
        "allowed_mentions": message["allowed_mentions"],
        "flags": message["flags"]
    });
    discord.write_in_thread(&thread_id, message["content"].as_str().unwrap(), changes);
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
    answer(&discord, &headers, |server| {
        server.changes += 1;
        body["id"] = json!(format!("70{}", server.changes));
        server.channels.push(body.clone());
        Json(body).into_response()
    })
}

async fn make_role(State(discord): State<FakeDiscord>, headers: HeaderMap, Json(mut body): Json<Value>) -> Response {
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

async fn make_webhook(
    State(discord): State<FakeDiscord>,
    Path(id): Path<String>,
    headers: HeaderMap,
    Json(mut body): Json<Value>,
) -> Response {
    answer(&discord, &headers, |server| {
        server.changes += 1;
        body["id"] = json!(format!("90{}", server.changes));
        body["channel_id"] = json!(id);
        body["token"] = json!("the-webhook-token");
        body["user"] = json!({ "id": BOT_ID });
        server.webhooks.push(body.clone());
        Json(body).into_response()
    })
}

async fn tell_channel(State(discord): State<FakeDiscord>, Path(id): Path<String>, headers: HeaderMap) -> Response {
    let last = discord.messages_in(&id).pop();
    answer(&discord, &headers, |server| {
        let Some(place) = server.place(&id) else {
            return unknown_channel();
        };
        let mut place = place.clone();
        place["last_message_id"] = last.map_or(Value::Null, |message| message["id"].clone());
        Json(place).into_response()
    })
}

async fn change_channel(
    State(discord): State<FakeDiscord>,
    Path(id): Path<String>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Response {
    answer(&discord, &headers, |server| {
        if server.refuses_moves && body.get("parent_id").is_some() {
            return (StatusCode::FORBIDDEN, Json(json!({ "message": "Missing Permissions" }))).into_response();
        }
        server.changes += 1;
        let Some(place) = server.place(&id) else {
            return unknown_channel();
        };
        for (name, value) in body.as_object().unwrap() {
            match name.as_str() {
                "archived" => place["thread_metadata"]["archived"] = value.clone(),
                "available_tags" => {
                    place[name] = value.clone();
                    for (index, tag) in place[name].as_array_mut().unwrap().iter_mut().enumerate() {
                        tag["id"] = json!(format!("60{index}"));
                    }
                }
                _ => place[name] = value.clone(),
            }
        }
        Json(place.clone()).into_response()
    })
}
