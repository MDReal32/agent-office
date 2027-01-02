use serde_json::json;

use super::name_speaker::name_speaker;
use super::thread_line::ThreadLine;
use super::thread_mirror::ThreadMirror;
use crate::work::discord::constants::{SUPPRESS_EMBEDS, SUPPRESS_NOTIFICATIONS};
use crate::work::discord::read_text::read_text;
use crate::work::discord::send_error::SendError;
use crate::work::discord::server::webhook::Webhook;
use crate::work::talk::talk_message::TalkMessage;

/// Says a word in its thread under the speaker's own name, without a sound, and answers its id.
pub async fn send_word(
    mirror: &ThreadMirror<'_>,
    webhook: &Webhook,
    message: &TalkMessage,
    line: &ThreadLine<'_>,
) -> Result<String, SendError> {
    let role = message.to.and_then(|to| line.places.roles.get(to.name()));
    let tag = role.map(|role| format!("<@&{role}> ")).unwrap_or_default();
    let body = json!({
        "content": format!("{tag}{}", message.text),
        "username": name_speaker(mirror.tools, message.speaker),
        "allowed_mentions": { "parse": [] },
        "flags": SUPPRESS_EMBEDS | SUPPRESS_NOTIFICATIONS
    });
    let path = format!(
        "/webhooks/{}/{}?wait=true&thread_id={}",
        webhook.id, webhook.token, line.thread_id
    );

    read_text(&mirror.client.post(&path, &body).await?, "id")
}
