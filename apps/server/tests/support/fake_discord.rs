use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

use axum::extract::{Path, Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post, put};
use axum::{Json, Router};
use futures_util::{SinkExt, StreamExt};
use indexmap::IndexMap;
use serde_json::{Value, json};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::broadcast;
use tokio_tungstenite::accept_async;
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::tungstenite::protocol::CloseFrame;

use super::fake_server::{COORDINATOR_ID, FakeServer, SERVER, server_routes};

pub const BOT_TOKEN: &str = "the-bot-token";
pub const MANAGER_TOKEN: &str = "the-manager-token";
pub const OWNER: &str = "42";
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
    /// Who reacted, as the message, the emoji and the person.
    reactions: Vec<(String, String, String)>,
    introductions: Vec<Value>,
    heartbeats: usize,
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
            .route(
                "/channels/{id}/messages/{message}/reactions/{emoji}",
                get(list_reactions),
            )
            .route(
                "/channels/{id}/messages/{message}/reactions/{emoji}/@me",
                put(take_reaction),
            )
            .route("/webhooks/{id}/{token}", post(take_words))
            .merge(server_routes())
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

    /// Somebody puts an emoji under a message in the server.
    pub fn react(&self, channel: &str, message: &str, emoji: &str, user: &str) {
        let reaction = (message.to_owned(), emoji.to_owned(), user.to_owned());
        self.lock().reactions.push(reaction);
        let event = json!({
            "user_id": user,
            "guild_id": SERVER,
            "channel_id": channel,
            "message_id": message,
            "emoji": { "id": null, "name": emoji }
        });
        self.events.send(("MESSAGE_REACTION_ADD", event)).unwrap_or_default();
    }

    /// The emojis a person put under a message.
    pub fn reactions(&self, message: &str, user: &str) -> Vec<String> {
        let state = self.lock();
        let is_theirs = |reaction: &&(String, String, String)| reaction.0 == message && reaction.2 == user;

        state
            .reactions
            .iter()
            .filter(is_theirs)
            .map(|reaction| reaction.1.clone())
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
        let event = json!({ "channel_id": DIRECT_CHANNEL, "user_id": OWNER, "timestamp": 1 });
        self.events.send(("TYPING_START", event)).unwrap();
    }

    /// Deletes everything the bot sent.
    pub fn delete_sent(&self) {
        self.lock().sent.clear();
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

    /// What the bot sent, with the channel it went to.
    pub fn sent(&self) -> Vec<(String, String)> {
        self.lock()
            .sent
            .values()
            .map(|(channel, body)| (channel.clone(), body["content"].as_str().unwrap().to_owned()))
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
                if payload["d"]["token"] != BOT_TOKEN && payload["d"]["token"] != MANAGER_TOKEN {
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
        let is_known = headers.get("authorization").is_some_and(|value| {
            [BOT_TOKEN, MANAGER_TOKEN]
                .map(|token| format!("Bot {token}"))
                .contains(&value.to_str().unwrap().to_owned())
        });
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
    let mut page: Vec<Value> = state
        .history
        .iter()
        .filter(|message| message["channel_id"] == *channel)
        .filter(|message| message["id"].as_str().unwrap().parse::<u64>().unwrap() > query["after"])
        .take(usize::try_from(query["limit"]).unwrap())
        .cloned()
        .collect();
    page.reverse();

    Json(page).into_response()
}

async fn take_message(
    State(discord): State<FakeDiscord>,
    Path(channel): Path<String>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Response {
    if let Some(refusal) = discord.refuse(&headers) {
        return refusal;
    }
    if body["content"].as_str().unwrap().chars().count() > 2000 {
        return StatusCode::BAD_REQUEST.into_response();
    }
    let nonce = body["nonce"].as_str().unwrap().to_owned();
    assert!(nonce.len() <= 25, "{nonce}");
    if channel != DIRECT_CHANNEL {
        return take_message_in_server(&discord, &channel, &body);
    }
    let mut state = discord.lock();
    let id = format!("sent-{nonce}");
    state.sent.entry(id.clone()).or_insert((channel, body));
    if state.loses_answers {
        return StatusCode::BAD_GATEWAY.into_response();
    }

    Json(json!({ "id": id })).into_response()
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
            "author": { "id": COORDINATOR_ID, "bot": true, "username": "Coordinator" },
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

async fn take_reaction(
    State(discord): State<FakeDiscord>,
    Path((channel, message, emoji)): Path<(String, String, String)>,
    headers: HeaderMap,
) -> Response {
    if let Some(refusal) = discord.refuse(&headers) {
        return refusal;
    }
    if !discord.reactions(&message, COORDINATOR_ID).contains(&emoji) {
        discord.react(&channel, &message, &emoji, COORDINATOR_ID);
    }

    StatusCode::NO_CONTENT.into_response()
}

async fn list_reactions(
    State(discord): State<FakeDiscord>,
    Path((_, message, emoji)): Path<(String, String, String)>,
    Query(query): Query<IndexMap<String, u64>>,
    headers: HeaderMap,
) -> Response {
    if let Some(refusal) = discord.refuse(&headers) {
        return refusal;
    }
    let state = discord.lock();
    let mut users: Vec<u64> = state
        .reactions
        .iter()
        .filter(|reaction| reaction.0 == message && reaction.1 == emoji)
        .map(|reaction| reaction.2.parse().unwrap())
        .filter(|&user| user > query["after"])
        .collect();
    users.sort_unstable();
    users.truncate(usize::try_from(query["limit"]).unwrap());
    let users: Vec<Value> = users
        .into_iter()
        .map(|user| json!({ "id": user.to_string() }))
        .collect();

    Json(users).into_response()
}

async fn edit_message(
    State(discord): State<FakeDiscord>,
    Path((_, id)): Path<(String, String)>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Response {
    if let Some(refusal) = discord.refuse(&headers) {
        return refusal;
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
    let mut counts: IndexMap<&str, (usize, bool)> = IndexMap::new();
    for (_, emoji, user) in state.reactions.iter().filter(|reaction| reaction.0 == id) {
        let count = counts.entry(emoji).or_default();
        count.0 += 1;
        count.1 |= user == COORDINATOR_ID;
    }
    message["reactions"] = counts
        .into_iter()
        .map(|(emoji, (count, me))| json!({ "count": count, "me": me, "emoji": { "id": null, "name": emoji } }))
        .collect();

    Json(message).into_response()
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
    if !discord.server().threads.iter().any(|known| known["id"] == **thread) {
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
