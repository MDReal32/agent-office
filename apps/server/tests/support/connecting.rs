use std::sync::Arc;

use futures_util::FutureExt;
use serde_json::json;

use super::play_good_agent::play_good_agent;
use super::scripted_claude::Script;
use super::scripted_turn::ScriptedTurn;

/// Good agents beside a coordinator that connects what the owner names after "connect", and has what they
/// name after "disconnect" asked about.
pub fn connecting() -> Script {
    Arc::new(|turn: ScriptedTurn| {
        async move {
            if !turn.is_for_the_coordinator() {
                return play_good_agent(turn).await;
            }
            let wanted = ["disconnect", "connect"].into_iter().find_map(|verb| {
                let named = turn.prompt.split(&format!("{verb} ")).nth(1)?;
                Some((format!("{verb}_repository"), named))
            });
            let Some((tool, named)) = wanted else {
                return Some(json!("Hi."));
            };
            let name = named.split_whitespace().next().unwrap();
            let arguments = json!({ "repository": name });

            Some(json!(turn.use_tool("office-home", &tool, arguments).await))
        }
        .boxed()
    })
}
