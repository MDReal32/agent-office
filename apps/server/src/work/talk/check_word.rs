use super::constants::WORD_LIMIT;

pub fn check_word(name: &str, text: &str) -> Result<(), String> {
    if text.trim().is_empty() || text.chars().count() > WORD_LIMIT {
        return Err(format!("{name} must be 1 to {WORD_LIMIT} characters"));
    }

    Ok(())
}
