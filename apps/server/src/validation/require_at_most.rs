/// Refuses a value of more than `max` characters, naming its field.
pub fn require_at_most(field: &str, value: &str, max: usize) -> Result<(), String> {
    if value.chars().count() > max {
        return Err(format!("{field}: must be at most {max} characters"));
    }

    Ok(())
}
