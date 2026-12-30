use serde_json::Value;

/// The first thing Discord says about a part of a request it refused. Its `errors` nest by field and
/// by index down to lists under `_errors`, each with a code and a message, and a part may be said in
/// a plain text too.
pub fn find_error_detail(errors: &Value) -> Option<&str> {
    match errors {
        Value::String(text) => Some(text),
        Value::Array(parts) => parts.iter().find_map(find_error_detail),
        Value::Object(fields) => fields
            .get("message")
            .and_then(Value::as_str)
            .or_else(|| fields.values().find_map(find_error_detail)),
        Value::Null | Value::Bool(_) | Value::Number(_) => None,
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::find_error_detail;

    #[test]
    fn finds_the_first_message_however_deep_it_is() {
        let field = json!({
            "parent_id": {
                "_errors": [
                    { "code": "SOME_LIMIT", "message": "The category is full." },
                    { "code": "OTHER", "message": "Something else." }
                ]
            }
        });
        let listed =
            json!({ "tags": { "0": { "name": { "_errors": [{ "code": "LONG", "message": "Too long." }] } } } });
        let field_called_message =
            json!({ "message": { "_errors": [{ "code": "EMPTY", "message": "Write something." }] } });

        assert_eq!(find_error_detail(&field), Some("The category is full."));
        assert_eq!(find_error_detail(&listed), Some("Too long."));
        assert_eq!(find_error_detail(&field_called_message), Some("Write something."));
        assert_eq!(
            find_error_detail(&json!({ "name": "is too long" })),
            Some("is too long")
        );
    }

    #[test]
    fn finds_nothing_where_discord_gave_no_details() {
        assert_eq!(find_error_detail(&json!(null)), None);
        assert_eq!(find_error_detail(&json!({})), None);
        assert_eq!(find_error_detail(&json!({ "_errors": [] })), None);
    }
}
