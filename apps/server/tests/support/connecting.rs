use std::sync::Arc;

use futures_util::FutureExt;
use serde_json::json;

use super::play_good_agent::play_good_agent;
use super::scripted_claude::Script;
use super::scripted_turn::ScriptedTurn;

/// Good agents beside a coordinator that connects what the owner names after "connect".
pub fn connecting() -> Script {
    Arc::new(|turn: ScriptedTurn| {
        async move {
            if !turn.is_for_the_coordinator() {
                return play_good_agent(turn).await;
            }
            let Some(name) = turn.prompt.split("connect ").nth(1) else {
                return Some(json!("Hi."));
            };
            let name = name.split_whitespace().next().unwrap();
            let arguments = json!({ "repository": name });

            Some(json!(
                turn.use_tool("office-home", "connect_repository", arguments).await
            ))
        }
        .boxed()
    })
}
