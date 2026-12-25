use super::constants::{VARIABLE_END, VARIABLE_START};

/// `text` with every `{{variable}}` replaced by its value, or which one has none. A value is never
/// read for variables itself.
pub fn fill_variables(text: &str, variables: &[(&str, &str)]) -> Result<String, String> {
    let mut filled = String::with_capacity(text.len());
    let mut rest = text;
    while let Some((before, after)) = rest.split_once(VARIABLE_START) {
        let Some((name, following)) = after.split_once(VARIABLE_END) else {
            return Err(format!("a {VARIABLE_START} is never closed"));
        };
        let Some((_, value)) = variables.iter().find(|(known, _)| *known == name) else {
            return Err(format!("{VARIABLE_START}{name}{VARIABLE_END} is not a variable"));
        };
        filled.push_str(before);
        filled.push_str(value);
        rest = following;
    }
    filled.push_str(rest);

    Ok(filled)
}

#[cfg(test)]
mod tests {
    use super::fill_variables;

    #[test]
    fn fills_each_variable_once() {
        let filled = fill_variables(
            "{{name}} of {{company}}.",
            &[("name", "Ada"), ("company", "{{name}} Ltd")],
        );

        assert_eq!(filled.unwrap(), "Ada of {{name}} Ltd.");
    }

    #[test]
    fn refuses_a_variable_it_does_not_know_and_one_left_open() {
        assert_eq!(fill_variables("{{who}}", &[]).unwrap_err(), "{{who}} is not a variable");
        assert_eq!(fill_variables("{{name", &[]).unwrap_err(), "a {{ is never closed");
    }
}
