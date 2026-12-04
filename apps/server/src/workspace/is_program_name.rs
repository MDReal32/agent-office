/// Whether `value` names a program alone, without arguments: letters, digits, `_`, `.` and `-`.
pub fn is_program_name(value: &str) -> bool {
    !value.is_empty()
        && value
            .chars()
            .all(|character| character.is_alphanumeric() || matches!(character, '_' | '.' | '-'))
}
