use serde_json::Value;

/// A channel of the server, with the tags a forum has.
#[derive(Debug, Clone, PartialEq)]
pub struct ServerChannel {
    pub id: String,
    pub tags: Vec<Value>,
}
