/// A start command without the variables it sets in front, and those. An agent's command may not set a
/// variable itself, so the office gives them to it instead.
pub fn split_variables(start: &str) -> (Vec<(String, String)>, &str) {
    let mut variables = Vec::new();
    let mut rest = start.trim_start();
    while let Some((word, following)) = rest.split_once(' ') {
        let Some((name, value)) = word.split_once('=') else {
            break;
        };
        let is_name = name.starts_with(|first: char| first.is_ascii_uppercase() || first == '_')
            && name
                .chars()
                .all(|letter| letter.is_ascii_uppercase() || letter.is_ascii_digit() || letter == '_');
        if !is_name || value.contains(['\'', '"', '$', '`', '\\', ';', '&', '|']) {
            break;
        }
        variables.push((name.to_owned(), value.to_owned()));
        rest = following.trim_start();
    }

    (variables, rest)
}

#[cfg(test)]
mod tests {
    use super::split_variables;

    #[test]
    fn takes_only_plain_variables_off_the_front() {
        let named = |name: &str, value: &str| (name.to_owned(), value.to_owned());

        assert_eq!(
            split_variables("PORT=4000 API_URL=http://localhost:4001 npm start"),
            (
                vec![named("PORT", "4000"), named("API_URL", "http://localhost:4001")],
                "npm start"
            )
        );
        for whole in [
            "npm start -- --port=4000",
            "NAME='two words' npm start",
            "Run `yarn dev`, then open it",
            "KEY=$SECRET npm start",
        ] {
            assert_eq!(split_variables(whole), (vec![], whole));
        }
    }
}
