/// `text` trimmed, or why it can't be `field`: it is empty once trimmed.
pub fn checked_text(field: &str, text: String) -> Result<String, String> {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return Err(format!("{field}: must not be empty"));
    }

    Ok(trimmed.to_owned())
}
