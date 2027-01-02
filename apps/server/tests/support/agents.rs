use serde_json::{Value, json};

pub fn leyla() -> Value {
    json!({
        "name": "Leyla",
        "gender": "female",
        "look": {
            "skin": "#f1c7a5",
            "hair": "bun",
            "hairColor": "#1c1917",
            "top": "#0d9488",
            "bottom": "#1e293b",
            "glasses": true,
            "beard": false
        }
    })
}

pub fn researcher() -> Value {
    json!({
        "id": "researcher",
        "description": "Reads papers and sums them up.",
        "department": "research",
        "model": "sonnet",
        "backupModel": "opus",
        "effort": "xhigh",
        "tools": ["Read", "Grep", "WebSearch"],
        "person": leyla(),
        "instructions": "You are the office's researcher."
    })
}

/// `base` with the fields of `changes` set.
pub fn with(base: Value, changes: Value) -> Value {
    let mut merged = base;
    for (key, value) in changes.as_object().unwrap() {
        merged[key] = value.clone();
    }

    merged
}

pub fn without_id(agent: Value) -> Value {
    let mut changes = agent;
    changes.as_object_mut().unwrap().remove("id");

    changes
}

/// What an agent's form sends to save `agent` in the room `room_id`, opened as `opened` in the room
/// `opened_room_id`.
pub fn agent_edit(room_id: Option<&str>, agent: &Value, opened_room_id: Option<&str>, opened: &Value) -> Value {
    json!({"roomId": room_id, "agent": agent, "replaces": {"roomId": opened_room_id, "agent": opened}})
}
