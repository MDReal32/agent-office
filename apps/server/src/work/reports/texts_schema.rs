use serde_json::{Value, json};

pub fn texts_schema(description: &str) -> Value {
    json!({ "type": "array", "items": { "type": "string" }, "description": description })
}
