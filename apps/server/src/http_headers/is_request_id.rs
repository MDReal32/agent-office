/// Whether a request id a caller sent may be kept: 8 to 128 letters, digits, `_`, `.` or `-`.
pub fn is_request_id(value: &str) -> bool {
    (8..=128).contains(&value.len())
        && value
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || matches!(character, '_' | '.' | '-'))
}
