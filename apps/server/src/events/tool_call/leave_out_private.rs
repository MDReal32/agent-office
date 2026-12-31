use serde_json::{Map, Value};

use super::constants::{FIELD_NAMES, FIELD_TARGET, FILE_TEXTS, TYPED_TEXTS};
use crate::work::text::hide_secrets::{HIDDEN, names_a_secret};

/// The arguments, however deep they are, without what is passed under a secret's name or typed into a
/// field that asks for one or that nothing is known of, and with only the length of a file's text.
pub fn leave_out_private(value: &Value) -> Value {
    match value {
        Value::Array(items) => Value::Array(items.iter().map(leave_out_private).collect()),
        Value::Object(fields) => {
            let is_private_field = is_private_field(fields);

            Value::Object(
                fields
                    .iter()
                    .map(|(name, field)| {
                        let is_typed = TYPED_TEXTS.contains(&name.as_str());
                        let told = match field {
                            Value::String(text) if FILE_TEXTS.contains(&name.as_str()) => {
                                Value::from(tell_length(text))
                            }
                            _ if names_a_secret(name) || (is_private_field && is_typed) => Value::from(HIDDEN),
                            _ => leave_out_private(field),
                        };
                        (name.clone(), told)
                    })
                    .collect::<Map<_, _>>(),
            )
        }
        other => other.clone(),
    }
}

fn is_private_field(fields: &Map<String, Value>) -> bool {
    let mut names = FIELD_NAMES
        .iter()
        .filter_map(|name| fields.get(*name)?.as_str())
        .peekable();
    if names.peek().is_none() {
        return fields.contains_key(FIELD_TARGET);
    }

    names.any(names_a_secret)
}

fn tell_length(text: &str) -> String {
    match text.lines().count() {
        1 => "1 line".to_owned(),
        lines => format!("{lines} lines"),
    }
}
