use serde_json::Value;

/// The id of a forum's tag.
pub fn find_tag(forum: &Value, name: &str) -> Option<Value> {
    forum["available_tags"]
        .as_array()?
        .iter()
        .find(|tag| tag["name"] == name)
        .map(|tag| tag["id"].clone())
}
