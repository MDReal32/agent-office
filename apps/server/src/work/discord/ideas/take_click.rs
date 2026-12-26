use serde_json::{Value, json};
use tokio::time::timeout;

use super::choose_buttons::choose_buttons;
use super::constants::{ANSWER_PRIVATELY, APPROVE, BUTTON_CLICK, CLICK_PATIENCE, ONLY_FOR_YOU, REJECT, UPDATE_MESSAGE};
use crate::work::discord::discord_api::DiscordApi;
use crate::work::flow::work_tools::WorkTools;
use crate::work::ideas::idea_state::IdeaState;

/// Goes by a button the owner pressed under a version of an idea. The first press decides. Discord wants
/// an answer at once, and shows the idea with it as it is now; anybody else only learns that it isn't
/// theirs to decide.
pub async fn take_click(tools: &WorkTools, api: &DiscordApi, event: &Value) -> rusqlite::Result<()> {
    let verdict = match event["data"]["custom_id"].as_str() {
        Some(APPROVE) => IdeaState::Approved,
        Some(REJECT) => IdeaState::Rejected,
        _ => return Ok(()),
    };
    if event["type"] != BUTTON_CLICK || event["guild_id"] != api.settings.server_id.as_str() {
        return Ok(());
    }
    let answer = if event["member"]["user"]["id"] == api.settings.owner_id.as_str() {
        decide(tools, event, verdict)?
    } else {
        say_privately("Only the owner decides on the ideas.")
    };
    let word = |name: &str| event[name].as_str().unwrap_or_default();
    let path = format!("/interactions/{}/{}/callback", word("id"), word("token"));
    match timeout(CLICK_PATIENCE, api.client.post(&path, &answer)).await {
        Ok(Ok(_)) => {}
        Ok(Err(error)) => tracing::warn!(%error, "a pressed button can't be answered"),
        Err(_) => tracing::warn!("a pressed button can't be answered in time"),
    }

    Ok(())
}

fn decide(tools: &WorkTools, event: &Value, verdict: IdeaState) -> rusqlite::Result<Value> {
    let post_id = event["channel_id"].as_str().unwrap_or_default();
    let message_id = event["message"]["id"].as_str().unwrap_or_default();
    let known = tools
        .ideas
        .store
        .idea_of_post(post_id)?
        .and_then(|idea| Some((idea.id, idea.find_word(message_id)?)));
    let Some((id, version)) = known else {
        return Ok(say_privately("I don't know this idea any more, sorry."));
    };
    tools.ideas.decide(id, verdict, Some(version), None)?;
    let idea = tools.ideas.store.idea(id)?;
    let buttons = idea.map_or_else(|| json!([]), |idea| choose_buttons(&idea, version));

    Ok(json!({ "type": UPDATE_MESSAGE, "data": { "components": buttons } }))
}

fn say_privately(text: &str) -> Value {
    json!({ "type": ANSWER_PRIVATELY, "data": { "content": text, "flags": ONLY_FOR_YOU } })
}
