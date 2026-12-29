use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

use axum::body::Bytes;
use axum::extract::{Path, Query, Request, State};
use axum::http::{HeaderMap, StatusCode};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use futures_util::{SinkExt, StreamExt};
use indexmap::IndexMap;
use serde_json::{Value, json};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::broadcast;
use tokio_tungstenite::accept_async;
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::tungstenite::protocol::CloseFrame;

use super::fake_server::{BOT_ID, FakeServer, SERVER, server_routes};

pub const BOT_TOKEN: &str = "the-bot-token";
pub const OWNER: &str = "42";
/// The picture behind every attached file whose name ends with `.png`.
pub const PICTURE: &[u8] = b"\x89PNG\r\n\x1a\nthe pixels";
pub const DIRECT_CHANNEL: &str = "500";

const HEARTBEAT: Duration = Duration::from_millis(200);

/// Discord's REST routes and its gateway on this machine, as far as the office uses them. It can go
/// down, forget its sessions and refuse a bot.
#[derive(Debug, Clone)]
pub struct FakeDiscord {
    pub address: String,
    gateway: String,
    state: Arc<Mutex<FakeDiscordState>>,
    server: Arc<Mutex<FakeServer>>,
    events: broadcast::Sender<(&'static str, Value)>,
    breaks: broadcast::Sender<()>,
}

#[derive(Debug, Default)]
struct FakeDiscordState {
    is_down: bool,
    is_silent: bool,
    loses_answers: bool,
    edits: usize,
    hidden: Hidden,
    forgets_sessions: bool,
    last_id: u64,
    history: Vec<Value>,
    missed: Vec<Value>,
    sent: IndexMap<String, (String, Value)>,
    /// What was answered to pressed buttons.
    click_answers: Vec<Value>,
    typed: Vec<String>,
    introductions: Vec<Value>,
    heartbeats: usize,
    /// Every request to the REST routes, as `GET /users/@me`.
    requests: Vec<String>,
}

/// Where the text of messages in the server is left out for the bots.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum Hidden {
    #[default]
    Nowhere,
    InTheGateway,
    Everywhere,
}

impl FakeDiscord {
    pub async fn start() -> Self {
        let rest = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let gateway = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let discord = Self {
            address: format!("http://{}", rest.local_addr().unwrap()),
            gateway: format!("ws://{}", gateway.local_addr().unwrap()),
            state: Arc::new(Mutex::new(FakeDiscordState {
                last_id: 2_000_000_000_000_000_000,
                ..FakeDiscordState::default()
            })),
            server: Arc::default(),
            events: broadcast::channel(64).0,
            breaks: broadcast::channel(4).0,
        };
        let routes = Router::new()
            .route("/gateway/bot", get(tell_gateway))
            .route("/users/@me/channels", post(open_direct_channel))
            .route("/channels/{id}/messages", get(list_messages).post(take_message))
            .route(
                "/channels/{id}/messages/{message}",
                get(tell_message).patch(edit_message),
            )
            .route("/channels/{id}/messages/{message}/threads", post(start_thread))
            .route("/channels/{id}/typing", post(type_in_channel))
            .route("/files/{name}", get(give_file))
            .route("/interactions/{message}/{token}/callback", post(answer_click))
            .route("/webhooks/{id}/{token}", post(take_words))
            .merge(server_routes())
            .layer(middleware::from_fn_with_state(discord.clone(), note_request))
            .with_state(discord.clone());
        tokio::spawn(async move { axum::serve(rest, routes).await.unwrap() });
        let served = discord.clone();
        tokio::spawn(async move {
            while let Ok((stream, _)) = gateway.accept().await {
                tokio::spawn(served.clone().serve(stream));
            }
        });

        discord
    }

    /// Ends every connection and answers nothing until it is up again.
    pub fn go_down(&self) {
        self.lock().is_down = true;
        self.breaks.send(()).unwrap_or_default();
    }

    pub fn come_back(&self) {
        self.lock().is_down = false;
    }

    pub fn hide_text(&self, hidden: Hidden) {
        self.lock().hidden = hidden;
    }

    /// The owner writes in a thread of the server's.
    pub fn write_in_thread(&self, thread: &str, text: &str, changes: Value) {
        let mut all = json!({ "guild_id": SERVER, "channel_id": thread });
        for (name, value) in changes.as_object().unwrap() {
            all[name] = value.clone();
        }
        self.write(text, all);
    }

    /// Somebody presses a button under a message in the server.
    pub fn press(&self, channel: &str, message: &str, button: &str, user: &str) {
        let event = json!({
            "id": message,
            "token": "the-click-token",
            "type": 3,
            "guild_id": SERVER,
            "channel_id": channel,
            "member": { "user": { "id": user } },
            "message": { "id": message },
            "data": { "component_type": 2, "custom_id": button }
        });
        self.events.send(("INTERACTION_CREATE", event)).unwrap_or_default();
    }

    pub fn click_answers(&self) -> Vec<Value> {
        self.lock().click_answers.clone()
    }

    /// The labels of the buttons under a message that can be pressed, or of those that can't.
    pub fn buttons(&self, message: &str, is_dead: bool) -> Vec<String> {
        let state = self.lock();
        let message = state.history.iter().find(|known| known["id"] == message).unwrap();
        let buttons = message["components"][0]["components"].as_array().into_iter().flatten();

        buttons
            .filter(|button| button["disabled"] == is_dead)
            .map(|button| button["label"].as_str().unwrap().to_owned())
            .collect()
    }

    /// Everything in a channel, with the name it was written under.
    pub fn words_in(&self, channel: &str) -> Vec<(String, String)> {
        let name = |message: &Value| message["author"]["username"].as_str().unwrap_or("the owner").to_owned();

        self.messages_in(channel)
            .iter()
            .map(|message| (name(message), message["content"].as_str().unwrap().to_owned()))
            .collect()
    }

    pub fn messages_in(&self, channel: &str) -> Vec<Value> {
        let state = self.lock();
        let is_in = |message: &&Value| message["channel_id"] == channel;

        state.history.iter().filter(is_in).cloned().collect()
    }

    pub fn has_lost_answers(&self) -> bool {
        self.lock().loses_answers
    }

    pub fn next_id(&self) -> String {
        let mut state = self.lock();
        state.last_id += 1;

        state.last_id.to_string()
    }

    pub fn forget_sessions(&self) {
        self.lock().forgets_sessions = true;
    }

    /// Takes what is sent, and answers as if it had not.
    pub fn lose_answers(&self, is_losing: bool) {
        self.lock().loses_answers = is_losing;
    }

    /// The owner starts to type to the bot.
    pub fn type_something(&self) {
        self.type_event(json!({ "channel_id": DIRECT_CHANNEL, "user_id": OWNER, "timestamp": 1 }));
    }

    /// The owner starts to type in a channel of the server's.
    pub fn type_in(&self, channel: &str) {
        let id = self.channel_id(channel);
        self.type_event(json!({ "guild_id": SERVER, "channel_id": id, "user_id": OWNER, "timestamp": 1 }));
    }

    fn type_event(&self, event: Value) {
        self.events.send(("TYPING_START", event)).unwrap();
    }

    /// Deletes everything the bot sent.
    pub fn delete_sent(&self) {
        self.lock().sent.clear();
    }

    /// How often the bot was shown typing.
    pub fn typed(&self) -> usize {
        self.lock().typed.len()
    }

    /// The channels the bot was shown typing in.
    pub fn typed_in(&self) -> Vec<String> {
        self.lock().typed.clone()
    }

    /// A file that comes with a message, with what Discord tells of it.
    pub fn attach(&self, name: &str) -> Value {
        json!({ "id": "1", "filename": name, "size": 20, "url": format!("{}/files/{name}", self.address) })
    }

    pub fn edits(&self) -> usize {
        self.lock().edits
    }

    pub fn stop_acknowledging(&self, is_silent: bool) {
        self.lock().is_silent = is_silent;
    }

    /// Somebody writes to the bot. The changes are over a plain direct message of the owner's.
    pub fn write(&self, text: &str, changes: Value) {
        let mut state = self.lock();
        state.last_id += 1;
        let mut message = json!({
            "id": state.last_id.to_string(),
            "channel_id": DIRECT_CHANNEL,
            "author": { "id": OWNER },
            "content": text,
            "type": 0
        });
        for (name, value) in changes.as_object().unwrap() {
            message[name] = value.clone();
        }
        state.history.push(message.clone());
        if state.hidden != Hidden::Nowhere && message.get("guild_id").is_some() {
            message["content"] = json!("");
        }
        if state.is_down || self.events.send(("MESSAGE_CREATE", message.clone())).is_err() {
            state.missed.push(message);
        }
    }

    pub fn channel_id(&self, name: &str) -> String {
        self.server().channel(name)["id"].as_str().unwrap().to_owned()
    }

    /// The owner writes in a channel of the server's.
    pub fn write_in(&self, channel: &str, text: &str, changes: Value) {
        self.write_in_thread(&self.channel_id(channel), text, changes);
    }

    /// What the bot sent in a channel of the server's.
    pub fn sent_in(&self, channel: &str) -> Vec<String> {
        self.sent_with(channel)
            .iter()
            .map(|body| body["content"].as_str().unwrap().to_owned())
            .collect()
    }

    /// The whole messages the bot sent in a channel of the server's, each with its id.
    pub fn sent_with(&self, channel: &str) -> Vec<Value> {
        let channel = self.channel_id(channel);

        self.lock()
            .sent
            .iter()
            .filter(|(_, (sent_in, _))| *sent_in == channel)
            .map(|(id, (_, body))| {
                let mut body = body.clone();
                body["id"] = json!(id);
                body
            })
            .collect()
    }

    fn find_sent(&self, channel: &str, nonce: &str) -> Option<String> {
        self.lock()
            .sent
            .iter()
            .find(|(_, (sent_in, body))| sent_in == channel && body["nonce"] == nonce)
            .map(|(id, _)| id.clone())
    }

    /// What the bot sent, with the channel it went to.
    pub fn sent(&self) -> Vec<(String, String)> {
        self.lock()
            .sent
            .values()
            .map(|(channel, body)| (channel.clone(), body["content"].as_str().unwrap().to_owned()))
            .collect()
    }

    /// What the bot sent the owner alone.
    pub fn sent_directly(&self) -> Vec<String> {
        self.sent()
            .into_iter()
            .filter(|(channel, _)| channel == DIRECT_CHANNEL)
            .map(|(_, text)| text)
            .collect()
    }

    pub fn sent_bodies(&self) -> Vec<Value> {
        self.lock().sent.values().map(|(_, body)| body.clone()).collect()
    }

    /// What the bot opened its connections with.
    pub fn introductions(&self) -> Vec<Value> {
        self.lock().introductions.clone()
    }

    pub fn heartbeats(&self) -> usize {
        self.lock().heartbeats
    }

    /// Every request the REST routes had, in order, as `GET /users/@me`.
    pub fn requests(&self) -> Vec<String> {
        self.lock().requests.clone()
    }

    pub fn server(&self) -> MutexGuard<'_, FakeServer> {
        self.server.lock().unwrap()
    }

    fn lock(&self) -> MutexGuard<'_, FakeDiscordState> {
        self.state.lock().unwrap()
    }

    async fn serve(self, stream: TcpStream) {
        if self.lock().is_down {
            return;
        }
        let mut events = self.events.subscribe();
        let mut breaks = self.breaks.subscribe();
        let mut socket = accept_async(stream).await.unwrap();
        let hello = json!({ "op": 10, "d": { "heartbeat_interval": HEARTBEAT.as_millis() as u64 } });
        socket.send(Message::text(hello.to_string())).await.unwrap();
        let mut sequence = 0;
        loop {
            let mut answers = Vec::new();
            tokio::select! {
                _ = breaks.recv() => return,
                event = events.recv() => {
                    let Ok(event) = event else { return };
                    answers.push(event);
                }
                frame = socket.next() => {
                    let Some(Ok(Message::Text(text))) = frame else { return };
                    let payload: Value = serde_json::from_str(&text).unwrap();
                    match self.answer(&payload) {
                        Answer::Events(events) => answers = events,
                        Answer::Payload(payload) => {
                            if socket.send(Message::text(payload.to_string())).await.is_err() {
                                return;
                            }
                        }
                        Answer::Close(code) => {
                            let frame = CloseFrame { code: code.into(), reason: "".into() };
                            socket.close(Some(frame)).await.unwrap_or_default();
                            return;
                        }
                        Answer::Nothing => {}
                    }
                }
            }
            for (name, event) in answers {
                sequence += 1;
                let payload = json!({ "op": 0, "t": name, "s": sequence, "d": event });
                if socket.send(Message::text(payload.to_string())).await.is_err() {
                    return;
                }
            }
        }
    }

    fn answer(&self, payload: &Value) -> Answer {
        let mut state = self.lock();
        match payload["op"].as_u64().unwrap() {
            1 => {
                state.heartbeats += 1;
                if state.is_silent {
                    return Answer::Nothing;
                }
                Answer::Payload(json!({ "op": 11 }))
            }
            2 => {
                state.introductions.push(payload.clone());
                if payload["d"]["token"] != BOT_TOKEN {
                    return Answer::Close(4004);
                }
                state.forgets_sessions = false;
                state.missed.clear();
                Answer::Events(vec![(
                    "READY",
                    json!({ "session_id": "session-1", "resume_gateway_url": self.gateway }),
                )])
            }
            6 => {
                state.introductions.push(payload.clone());
                if state.forgets_sessions {
                    return Answer::Payload(json!({ "op": 9, "d": false }));
                }
                let mut events: Vec<_> = state
                    .missed
                    .drain(..)
                    .map(|message| ("MESSAGE_CREATE", message))
                    .collect();
                events.push(("RESUMED", json!({})));
                Answer::Events(events)
            }
            _ => Answer::Nothing,
        }
    }

    pub fn refuse(&self, headers: &HeaderMap) -> Option<Response> {
        if self.lock().is_down {
            return Some(StatusCode::SERVICE_UNAVAILABLE.into_response());
        }
        let is_known = headers
            .get("authorization")
            .is_some_and(|value| value.to_str().unwrap() == format!("Bot {BOT_TOKEN}"));
        let is_named = headers
            .get("user-agent")
            .is_some_and(|value| value.to_str().unwrap().starts_with("DiscordBot ("));

        (!is_known || !is_named).then(|| {
            (
                StatusCode::UNAUTHORIZED,
                Json(json!({ "message": "401: Unauthorized" })),
            )
                .into_response()
        })
    }
}

enum Answer {
    Events(Vec<(&'static str, Value)>),
    Payload(Value),
    Close(u16),
    Nothing,
}

async fn note_request(State(discord): State<FakeDiscord>, request: Request, next: Next) -> Response {
    let asked = format!("{} {}", request.method(), request.uri().path());
    discord.lock().requests.push(asked);

    next.run(request).await
}

async fn tell_gateway(State(discord): State<FakeDiscord>, headers: HeaderMap) -> Response {
    discord
        .refuse(&headers)
        .unwrap_or_else(|| Json(json!({ "url": discord.gateway })).into_response())
}

async fn open_direct_channel(
    State(discord): State<FakeDiscord>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Response {
    assert_eq!(body["recipient_id"], OWNER);

    discord
        .refuse(&headers)
        .unwrap_or_else(|| Json(json!({ "id": DIRECT_CHANNEL })).into_response())
}

async fn list_messages(
    State(discord): State<FakeDiscord>,
    Path(channel): Path<String>,
    Query(query): Query<IndexMap<String, u64>>,
    headers: HeaderMap,
) -> Response {
    if let Some(refusal) = discord.refuse(&headers) {
        return refusal;
    }
    let state = discord.lock();
    let after = query.get("after").copied();
    let limit = usize::try_from(query["limit"]).unwrap();
    let mut page: Vec<Value> = state
        .history
        .iter()
        .filter(|message| message["channel_id"] == *channel)
        .filter(|message| after.is_none_or(|after| message["id"].as_str().unwrap().parse::<u64>().unwrap() > after))
        .cloned()
        .collect();
    if after.is_none() {
        page.drain(..page.len().saturating_sub(limit));
    }
    page.truncate(limit);
    page.reverse();

    Json(page).into_response()
}

async fn take_message(
    State(discord): State<FakeDiscord>,
    Path(channel): Path<String>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    if let Some(refusal) = discord.refuse(&headers) {
        return refusal;
    }
    let body = read_body(&headers, &body);
    if body["content"].as_str().unwrap().chars().count() > 2000 {
        return StatusCode::BAD_REQUEST.into_response();
    }
    let is_known = channel == DIRECT_CHANNEL || discord.server().has_place(&channel);
    if !is_known {
        return unknown_channel();
    }
    let nonce = body["nonce"].as_str().unwrap().to_owned();
    assert!(nonce.len() <= 25, "{nonce}");
    let is_thread = discord.server().threads.iter().any(|thread| thread["id"] == channel);
    if is_thread {
        return take_message_in_server(&discord, &channel, &body);
    }
    let known = discord.find_sent(&channel, &nonce);
    let id = known.unwrap_or_else(|| {
        let id = discord.next_id();
        discord.lock().sent.insert(id.clone(), (channel, body));

        id
    });
    if discord.has_lost_answers() {
        return StatusCode::BAD_GATEWAY.into_response();
    }

    Json(json!({ "id": id })).into_response()
}

/// A message's JSON, with what its files hold under `files` when it brings some.
fn read_body(headers: &HeaderMap, body: &[u8]) -> Value {
    let kind = headers["content-type"].to_str().unwrap();
    let Some((_, boundary)) = kind.split_once("boundary=") else {
        return serde_json::from_slice(body).unwrap();
    };
    let text = String::from_utf8_lossy(body);
    let parts: Vec<(&str, &str)> = text
        .split(&format!("--{boundary}"))
        .filter_map(|part| part.trim_end().split_once("\r\n\r\n"))
        .collect();
    let (_, message) = parts[0];
    let mut message: Value = serde_json::from_str(message).unwrap();
    message["files"] = parts[1..].iter().map(|(_, content)| *content).collect();

    message
}

async fn type_in_channel(
    State(discord): State<FakeDiscord>,
    Path(channel): Path<String>,
    headers: HeaderMap,
) -> Response {
    if let Some(refusal) = discord.refuse(&headers) {
        return refusal;
    }
    discord.lock().typed.push(channel);

    StatusCode::NO_CONTENT.into_response()
}

/// Discord's files are had without a token, so none may come with the request.
async fn give_file(Path(name): Path<String>, headers: HeaderMap) -> Response {
    assert!(headers.get("authorization").is_none());
    match name.rsplit_once('.').unwrap().1 {
        "png" => PICTURE.to_vec().into_response(),
        "gone" => StatusCode::NOT_FOUND.into_response(),
        _ => "just text".into_response(),
    }
}

/// Takes what the coordinator's bot says in a thread, once for each nonce.
fn take_message_in_server(discord: &FakeDiscord, channel: &str, body: &Value) -> Response {
    if !discord.server().open_thread(channel) {
        return unknown_channel();
    }
    let known = discord
        .messages_in(channel)
        .into_iter()
        .find(|message| message["nonce"] == body["nonce"]);
    if known.is_none() {
        let changes = json!({
            "author": { "id": BOT_ID, "bot": true, "username": "Coordinator" },
            "nonce": body["nonce"],
            "allowed_mentions": body["allowed_mentions"],
            "flags": body["flags"]
        });
        discord.write_in_thread(channel, body["content"].as_str().unwrap(), changes);
    }
    if discord.has_lost_answers() {
        return StatusCode::BAD_GATEWAY.into_response();
    }
    let message = known.or_else(|| discord.messages_in(channel).pop());

    Json(message.unwrap()).into_response()
}

pub fn unknown_channel() -> Response {
    let answer = json!({ "code": 10003, "message": "Unknown Channel" });

    (StatusCode::NOT_FOUND, Json(answer)).into_response()
}

async fn answer_click(
    State(discord): State<FakeDiscord>,
    Path((message, token)): Path<(String, String)>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Response {
    if let Some(refusal) = discord.refuse(&headers) {
        return refusal;
    }
    assert_eq!(token, "the-click-token");
    if body["type"] == 7 {
        change_buttons(&discord, &message, &body["data"]);
    }
    discord.lock().click_answers.push(body);

    StatusCode::NO_CONTENT.into_response()
}

fn change_buttons(discord: &FakeDiscord, message: &str, body: &Value) {
    let mut state = discord.lock();
    let known = state.history.iter_mut().find(|known| known["id"] == message);
    known.unwrap()["components"] = body["components"].clone();
}

async fn edit_message(
    State(discord): State<FakeDiscord>,
    Path((channel, id)): Path<(String, String)>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Response {
    if let Some(refusal) = discord.refuse(&headers) {
        return refusal;
    }
    let is_thread = discord.server().threads.iter().any(|thread| thread["id"] == channel);
    if is_thread {
        if discord.server().is_archived(&channel) {
            let answer = json!({ "code": 50083, "message": "Thread is archived" });
            return (StatusCode::BAD_REQUEST, Json(answer)).into_response();
        }
        change_buttons(&discord, &id, &body);
        return Json(json!({ "id": id })).into_response();
    }
    if body["content"].as_str().unwrap().chars().count() > 2000 {
        return StatusCode::BAD_REQUEST.into_response();
    }
    let mut state = discord.lock();
    let Some((_, sent)) = state.sent.get_mut(&id) else {
        let answer = json!({ "code": 10008, "message": "Unknown Message" });
        return (StatusCode::NOT_FOUND, Json(answer)).into_response();
    };
    sent["content"] = body["content"].clone();
    state.edits += 1;

    Json(json!({ "id": id })).into_response()
}

async fn tell_message(
    State(discord): State<FakeDiscord>,
    Path((_, id)): Path<(String, String)>,
    headers: HeaderMap,
) -> Response {
    if let Some(refusal) = discord.refuse(&headers) {
        return refusal;
    }
    let state = discord.lock();
    let mut message = state
        .history
        .iter()
        .find(|message| message["id"] == id)
        .unwrap()
        .clone();
    if state.hidden == Hidden::Everywhere {
        message["content"] = json!("");
    }
    Json(message).into_response()
}

/// Starts the one thread a message can have, which gets the message's id.
async fn start_thread(
    State(discord): State<FakeDiscord>,
    Path((channel, message)): Path<(String, String)>,
    headers: HeaderMap,
    Json(mut body): Json<Value>,
) -> Response {
    if let Some(refusal) = discord.refuse(&headers) {
        return refusal;
    }
    let is_there = discord
        .lock()
        .sent
        .get(&message)
        .is_some_and(|(sent_in, _)| *sent_in == channel);
    if !is_there {
        let answer = json!({ "code": 10008, "message": "Unknown Message" });
        return (StatusCode::NOT_FOUND, Json(answer)).into_response();
    }
    if discord.server().threads.iter().any(|thread| thread["id"] == message) {
        let answer = json!({ "code": 160_004, "message": "A thread has already been created for this message" });
        return (StatusCode::BAD_REQUEST, Json(answer)).into_response();
    }
    body["id"] = json!(message);
    body["parent_id"] = json!(channel);
    discord.server().threads.push(body.clone());
    if discord.has_lost_answers() {
        return StatusCode::BAD_GATEWAY.into_response();
    }

    Json(body).into_response()
}

/// Takes what is said through a webhook, and tells everybody of it.
async fn take_words(
    State(discord): State<FakeDiscord>,
    Path((id, token)): Path<(String, String)>,
    Query(query): Query<IndexMap<String, String>>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Response {
    if let Some(refusal) = discord.refuse(&headers) {
        return refusal;
    }
    let is_known = discord
        .server()
        .webhooks
        .iter()
        .any(|webhook| webhook["id"] == id && webhook["token"] == token);
    if !is_known {
        let answer = json!({ "code": 10015, "message": "Unknown Webhook" });
        return (StatusCode::NOT_FOUND, Json(answer)).into_response();
    }
    assert_eq!(query["wait"], "true");
    let thread = &query["thread_id"];
    let is_in_its_channel = {
        let server = discord.server();
        let webhook = server.webhooks.iter().find(|webhook| webhook["id"] == id).unwrap();

        server
            .threads
            .iter()
            .any(|known| known["id"] == **thread && known["parent_id"] == webhook["channel_id"])
    };
    if !is_in_its_channel {
        return unknown_channel();
    }
    let changes = json!({
        "webhook_id": id,
        "author": { "id": id, "bot": true, "username": body["username"] },
        "allowed_mentions": body["allowed_mentions"],
        "flags": body["flags"]
    });
    discord.write_in_thread(thread, body["content"].as_str().unwrap(), changes);
    if discord.has_lost_answers() {
        return StatusCode::BAD_GATEWAY.into_response();
    }

    Json(discord.messages_in(thread).pop().unwrap()).into_response()
}
