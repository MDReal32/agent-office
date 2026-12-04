use super::constants::MAX_ACTIVITY_TEXT_LENGTH;

/// Why `text` can't be `field`: it is longer than the hook may report.
pub fn check_activity_text(field: &str, text: Option<&str>) -> Result<(), String> {
    let Some(text) = text else {
        return Ok(());
    };
    if text.encode_utf16().count() > MAX_ACTIVITY_TEXT_LENGTH {
        return Err(format!(
            "{field}: must be at most {MAX_ACTIVITY_TEXT_LENGTH} characters"
        ));
    }

    Ok(())
}
