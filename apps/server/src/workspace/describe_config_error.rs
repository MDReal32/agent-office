use super::read_quoted_field::read_quoted_field as quoted_field;

/// Names the wrong field the way `office.yml` writes it, such as `writers.hr-policy.paths`, from where
/// serde stopped and why.
pub fn describe_config_error(path: &str, message: &str) -> String {
    let parent = if path == "." { "" } else { path };
    let field_of = |name: &str| {
        if parent.is_empty() {
            name.to_owned()
        } else {
            format!("{parent}.{name}")
        }
    };

    if let Some(name) = quoted_field(message, "missing field `") {
        return format!("{}: is required", field_of(name));
    }
    if let Some(name) = quoted_field(message, "unknown field `") {
        let field = if parent == name || parent.ends_with(&format!(".{name}")) {
            parent.to_owned()
        } else {
            field_of(name)
        };
        return format!("{field}: is not a setting the office reads");
    }
    if parent.is_empty() {
        return message.to_owned();
    }

    format!("{parent}: {message}")
}
