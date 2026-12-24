use serde_json::{Value, json};

use super::constants::{BRANCH_NAME_MAX_LENGTH, BRANCH_NAME_PATTERN, PULL_REQUEST_TITLE_MAX_LENGTH};

/// The JSON Schema of a `HireDescription`, which HR answers in.
pub fn hire_description_schema() -> Value {
    let text = json!({ "type": "string", "minLength": 1 });

    json!({
        "type": "object",
        "additionalProperties": false,
        "required": ["branch", "commitMessage", "title", "body", "announcement"],
        "properties": {
            "branch": { "type": "string", "pattern": BRANCH_NAME_PATTERN, "maxLength": BRANCH_NAME_MAX_LENGTH },
            "commitMessage": text,
            "title": { "type": "string", "minLength": 1, "maxLength": PULL_REQUEST_TITLE_MAX_LENGTH },
            "body": text,
            "announcement": text,
        },
    })
}
