use serde_norway::{Mapping, Value};

/// Sets `key` where it stands, or right after `previous` when the settings have no such key yet, first
/// when nothing is before it.
pub fn insert_setting_after(mut settings: Mapping, previous: Option<&str>, key: &str, value: Value) -> Mapping {
    if let Some(present) = settings.get_mut(key) {
        *present = value;
        return settings;
    }

    let position = previous
        .and_then(|previous| settings.keys().position(|present| present == previous))
        .map_or(0, |position| position + 1);
    let mut entries: Vec<(Value, Value)> = settings.into_iter().collect();
    entries.insert(position, (Value::from(key), value));

    entries.into_iter().collect()
}

#[cfg(test)]
mod tests {
    use serde_norway::{Mapping, Value};

    use super::insert_setting_after;

    #[test]
    fn sets_a_setting_in_place_and_a_new_one_after_the_one_before_it() {
        let settings: Mapping = serde_norway::from_str("name: hr\nmodel: opus\ntools: Read\n").unwrap();

        let settings = insert_setting_after(settings, None, "name", Value::from("it"));
        let settings = insert_setting_after(settings, Some("model"), "effort", Value::from("high"));

        assert_eq!(
            serde_norway::to_string(&settings).unwrap(),
            "name: it\nmodel: opus\neffort: high\ntools: Read\n"
        );
    }
}
