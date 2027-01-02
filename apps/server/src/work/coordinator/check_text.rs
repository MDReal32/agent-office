use super::constants::MAX_TEXT_LENGTH;

pub fn check_text(text: &str) -> Result<(), String> {
    if text.trim().is_empty() || text.chars().count() > MAX_TEXT_LENGTH {
        return Err(format!("text must be 1 to {MAX_TEXT_LENGTH} characters"));
    }

    Ok(())
}
