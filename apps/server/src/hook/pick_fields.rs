use serde_json::{Map, Value};

use super::cut_text::cut_text;

/// The named fields of `source` that are set, with long texts cut.
pub fn pick_fields<'a>(source: &Map<String, Value>, fields: impl IntoIterator<Item = &'a str>) -> Map<String, Value> {
    fields
        .into_iter()
        .filter_map(|field| {
            let value = match source.get(field)? {
                Value::Null => return None,
                Value::String(text) => Value::from(cut_text(text)),
                value => value.clone(),
            };
            Some((field.to_owned(), value))
        })
        .collect()
}
