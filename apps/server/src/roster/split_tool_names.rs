/// The tools in a comma-separated list, blanks and spaces around them included. A comma inside a
/// tool's brackets belongs to that tool, as in `Bash(git add:*, git commit:*)`.
pub fn split_tool_names(list: &str) -> impl Iterator<Item = &str> {
    let mut open_brackets = 0_usize;

    list.split(move |letter: char| {
        match letter {
            '(' => open_brackets += 1,
            ')' => open_brackets = open_brackets.saturating_sub(1),
            _ => {}
        }

        letter == ',' && open_brackets == 0
    })
}

#[cfg(test)]
mod tests {
    use super::split_tool_names;

    fn split(list: &str) -> Vec<&str> {
        split_tool_names(list).collect()
    }

    #[test]
    fn splits_only_on_commas_outside_brackets() {
        assert_eq!(split("Read,Grep"), ["Read", "Grep"]);
        assert_eq!(
            split("Read,Bash(git add:*, git commit:*),Agent(a(b, c), d)"),
            ["Read", "Bash(git add:*, git commit:*)", "Agent(a(b, c), d)"]
        );
        assert_eq!(split("a),b"), ["a)", "b"]);
    }
}
