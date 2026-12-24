const DEFAULT_INDENTATION: &str = "  ";

/// What the first indented line of a JSON file is indented with.
pub fn find_indentation(text: &str) -> String {
    text.lines()
        .map(|line| &line[..line.len() - line.trim_start().len()])
        .find(|indentation| !indentation.is_empty())
        .unwrap_or(DEFAULT_INDENTATION)
        .to_owned()
}

#[cfg(test)]
mod tests {
    use super::find_indentation;

    #[test]
    fn keeps_the_indentation_a_file_has() {
        assert_eq!(find_indentation("{\n\t\"name\": \"a\"\n}\n"), "\t");
        assert_eq!(
            find_indentation("{\n    \"a\": {\n        \"b\": 1\n    }\n}\n"),
            "    "
        );
        assert_eq!(find_indentation("{}\n"), "  ");
        assert_eq!(find_indentation(""), "  ");
    }
}
