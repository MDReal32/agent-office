/// Refuses an empty value, naming its field.
pub fn require_filled(field: &str, value: &str) -> Result<(), String> {
    if value.is_empty() {
        return Err(format!("{field}: must not be empty"));
    }

    Ok(())
}
