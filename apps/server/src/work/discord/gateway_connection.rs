use std::time::Duration;

use futures_util::{SinkExt, StreamExt};
use serde_json::{Value, json};
use tokio::net::TcpStream;
use tokio::time::{Instant, timeout};
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::tungstenite::protocol::CloseFrame;
use tokio_tungstenite::{MaybeTlsStream, WebSocketStream, connect_async};

use super::catch_up::catch_up;
use super::connection_end::ConnectionEnd;
use super::constants::{
    ANSWER_TIMEOUT, CLOSE_TO_RESUME, GATEWAY_QUERY, INTENT_DIRECT_MESSAGES, INTENT_GUILD_MESSAGES,
    INTENT_MESSAGE_CONTENT,
};
use super::discord_api::DiscordApi;
use super::discord_message::DiscordMessage;
use super::gateway_opcode::{
    DISPATCH, HEARTBEAT, HEARTBEAT_ACKNOWLEDGED, HELLO, IDENTIFY, INVALID_SESSION, RECONNECT, RESUME,
};
use super::gateway_payload::GatewayPayload;
use super::gateway_session::GatewaySession;
use super::random_part::random_part;
use super::take_message::take_message;
use crate::work::service::work_service::WorkService;

/// One connection to Discord's gateway, from its greeting to its end.
pub struct GatewayConnection<'a> {
    work: &'a WorkService,
    api: &'a DiscordApi,
    session: &'a mut Option<GatewaySession>,
    socket: WebSocketStream<MaybeTlsStream<TcpStream>>,
    is_acknowledged: bool,
}

impl<'a> GatewayConnection<'a> {
    pub async fn open(
        work: &'a WorkService,
        api: &'a DiscordApi,
        session: &'a mut Option<GatewaySession>,
    ) -> Result<Self, String> {
        let address = match session {
            Some(session) => session.resume_url.clone(),
            None => api.gateway_url().await.map_err(|error| error.to_string())?,
        };
        let address = format!("{}{GATEWAY_QUERY}", address.trim_end_matches('/'));
        let (socket, _) = timeout(ANSWER_TIMEOUT, connect_async(address))
            .await
            .map_err(|_| "Discord's gateway doesn't answer".to_owned())?
            .map_err(|error| error.to_string())?;

        Ok(Self {
            work,
            api,
            session,
            socket,
            is_acknowledged: true,
        })
    }

    /// Listens until the connection ends, and answers how to go on.
    pub async fn listen(mut self, with_content: bool) -> Result<ConnectionEnd, String> {
        let hello = timeout(ANSWER_TIMEOUT, self.next())
            .await
            .map_err(|_| "Discord's gateway doesn't greet".to_owned())??;
        let hello = match hello {
            Ok(payload) if payload.op == HELLO => payload,
            Ok(_) => return Err("Discord's gateway didn't greet first".to_owned()),
            Err(end) => return Ok(end),
        };
        let interval = hello.d["heartbeat_interval"]
            .as_u64()
            .filter(|&interval| interval > 0)
            .map(Duration::from_millis)
            .ok_or("Discord's greeting has no heartbeat")?;
        self.introduce(with_content).await?;

        let mut next_beat = Instant::now() + interval.mul_f64(random_part());
        loop {
            let payload = tokio::select! {
                () = tokio::time::sleep_until(next_beat) => {
                    if !self.is_acknowledged {
                        self.close().await;
                        return Ok(ConnectionEnd::Resume);
                    }
                    self.is_acknowledged = false;
                    self.beat().await?;
                    next_beat = Instant::now() + interval;
                    continue;
                }
                payload = self.next() => payload?,
            };
            let end = match payload {
                Ok(payload) => self.take(payload).await?,
                Err(end) => Some(end),
            };
            if let Some(end) = end {
                self.close().await;
                return Ok(end);
            }
        }
    }

    async fn introduce(&mut self, with_content: bool) -> Result<(), String> {
        let token = &self.api.settings.token;
        let payload = match &self.session {
            Some(session) => json!({
                "op": RESUME,
                "d": { "token": token, "session_id": session.id, "seq": session.sequence }
            }),
            None => {
                let mut intents = INTENT_DIRECT_MESSAGES;
                if self.api.settings.channel_id.is_some() {
                    intents |= INTENT_GUILD_MESSAGES;
                }
                if self.api.settings.channel_id.is_some() && with_content {
                    intents |= INTENT_MESSAGE_CONTENT;
                }
                json!({
                    "op": IDENTIFY,
                    "d": {
                        "token": token,
                        "intents": intents,
                        "properties": {
                            "os": std::env::consts::OS,
                            "browser": "agent-office",
                            "device": "agent-office"
                        }
                    }
                })
            }
        };

        self.send(&payload).await
    }

    async fn take(&mut self, payload: GatewayPayload) -> Result<Option<ConnectionEnd>, String> {
        if let (Some(session), Some(sequence)) = (self.session.as_mut(), payload.s) {
            session.sequence = Some(sequence);
        }
        match payload.op {
            DISPATCH => return self.take_event(payload).await,
            HEARTBEAT => self.beat().await?,
            HEARTBEAT_ACKNOWLEDGED => self.is_acknowledged = true,
            RECONNECT => return Ok(Some(ConnectionEnd::Resume)),
            INVALID_SESSION if payload.d == Value::Bool(true) => return Ok(Some(ConnectionEnd::Resume)),
            INVALID_SESSION => return Ok(Some(ConnectionEnd::StartAnew)),
            _ => {}
        }

        Ok(None)
    }

    async fn take_event(&mut self, payload: GatewayPayload) -> Result<Option<ConnectionEnd>, String> {
        match payload.t.as_deref() {
            Some("READY") => {
                let text = |name: &str| payload.d[name].as_str().map(str::to_owned);
                let (Some(id), Some(resume_url)) = (text("session_id"), text("resume_gateway_url")) else {
                    return Err("Discord's session has no id".to_owned());
                };
                *self.session = Some(GatewaySession {
                    id,
                    resume_url,
                    sequence: payload.s,
                });
                if let Err(error) = catch_up(self.work, self.api).await {
                    tracing::warn!(%error, "the messages from before can't be read from Discord yet");
                    return Ok(Some(ConnectionEnd::StartAnew));
                }
                tracing::info!("connected to Discord");
                self.work.tools.outgoing.notify_one();
            }
            Some("RESUMED") => self.work.tools.outgoing.notify_one(),
            Some("MESSAGE_CREATE") => match serde_json::from_value::<DiscordMessage>(payload.d) {
                Ok(message) => {
                    take_message(self.work, &self.api.settings, &message).map_err(|error| error.to_string())?;
                }
                Err(error) => tracing::warn!(%error, "a Discord message of an unknown form is skipped"),
            },
            _ => {}
        }

        Ok(None)
    }

    /// The next payload, or how the connection ended.
    async fn next(&mut self) -> Result<Result<GatewayPayload, ConnectionEnd>, String> {
        loop {
            match self.socket.next().await {
                Some(Ok(Message::Text(text))) => {
                    return serde_json::from_str(&text).map(Ok).map_err(|error| error.to_string());
                }
                Some(Ok(Message::Close(frame))) => {
                    let code = frame.map(|frame| u16::from(frame.code));
                    return Ok(Err(ConnectionEnd::of_close_code(code)));
                }
                Some(Ok(_)) => {}
                Some(Err(error)) => return Err(error.to_string()),
                None => return Ok(Err(ConnectionEnd::Resume)),
            }
        }
    }

    async fn beat(&mut self) -> Result<(), String> {
        let sequence = self.session.as_ref().and_then(|session| session.sequence);

        self.send(&json!({ "op": HEARTBEAT, "d": sequence })).await
    }

    async fn send(&mut self, payload: &Value) -> Result<(), String> {
        timeout(ANSWER_TIMEOUT, self.socket.send(Message::text(payload.to_string())))
            .await
            .map_err(|_| "Discord's gateway takes nothing".to_owned())?
            .map_err(|error| error.to_string())
    }

    async fn close(&mut self) {
        let frame = CloseFrame {
            code: CLOSE_TO_RESUME.into(),
            reason: "".into(),
        };
        let closed = timeout(ANSWER_TIMEOUT, self.socket.close(Some(frame))).await;
        if !matches!(closed, Ok(Ok(()))) {
            tracing::debug!("the connection to Discord was already gone");
        }
    }
}
