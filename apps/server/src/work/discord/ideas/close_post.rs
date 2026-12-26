use serde_json::{Value, json};

use super::constants::TAG_LIMIT;
use crate::work::discord::discord_api::DiscordApi;
use crate::work::discord::send_error::SendError;
use crate::work::discord::server::constants::{APPROVED_TAG, REJECTED_TAG};
use crate::work::ideas::idea_state::IdeaState;

/// Tags the post with the verdict, beside the owner's own tags, and puts it away.
pub async fn close_post(api: &DiscordApi, forum_id: &str, post_id: &str, state: IdeaState) -> Result<(), SendError> {
    let path = format!("/channels/{post_id}");
    let post = api.client.get(&path).await?;
    let forum = api.client.get(&format!("/channels/{forum_id}")).await;
    let forum = match forum {
        Err(SendError::Gone) => return Err(SendError::Forbidden("the ideas channel was deleted".to_owned())),
        forum => forum?,
    };
    if post["thread_metadata"]["archived"] == true {
        api.client.patch(&path, &json!({ "archived": false })).await?;
    }
    let body = json!({ "applied_tags": choose_tags(&post, &forum, state), "archived": true });

    api.client.patch(&path, &body).await.map(|_| ())
}

fn choose_tags(post: &Value, forum: &Value, state: IdeaState) -> Vec<Value> {
    let name = if state == IdeaState::Approved {
        APPROVED_TAG
    } else {
        REJECTED_TAG
    };
    let verdict = forum["available_tags"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|tag| tag["name"] == name)
        .map(|tag| tag["id"].clone());
    let mut tags: Vec<Value> = verdict.into_iter().collect();
    for tag in post["applied_tags"].as_array().into_iter().flatten() {
        if !tags.contains(tag) && tags.len() < TAG_LIMIT {
            tags.push(tag.clone());
        }
    }

    tags
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::choose_tags;
    use crate::work::ideas::idea_state::IdeaState;

    #[test]
    fn puts_the_verdict_beside_the_owners_tags() {
        let forum = json!({ "available_tags": [
            { "id": "1", "name": "Approved" }, { "id": "2", "name": "Rejected" }, { "id": "3", "name": "Later" }
        ] });
        let post = json!({ "applied_tags": ["3", "2"] });

        assert_eq!(choose_tags(&post, &forum, IdeaState::Rejected), ["2", "3"]);
        assert_eq!(
            choose_tags(&json!({}), &json!({}), IdeaState::Approved),
            Vec::<serde_json::Value>::new()
        );
    }
}
