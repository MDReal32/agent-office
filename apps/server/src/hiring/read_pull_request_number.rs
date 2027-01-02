/// The number a pull request's link ends in, or None when `link` is something else.
pub fn read_pull_request_number(link: &str) -> Option<u32> {
    let (_, number) = link.rsplit_once("/pull/")?;
    if !number.chars().all(|digit| digit.is_ascii_digit()) {
        return None;
    }

    number.parse().ok()
}

#[cfg(test)]
mod tests {
    use super::read_pull_request_number;

    #[test]
    fn reads_the_number_from_a_pull_requests_link_and_nothing_else() {
        assert_eq!(
            read_pull_request_number("https://github.com/example-org/workspace/pull/42"),
            Some(42)
        );
        assert_eq!(read_pull_request_number("Warning: 1 uncommitted change"), None);
        assert_eq!(
            read_pull_request_number("https://github.com/example-org/workspace/pull/+4"),
            None
        );
    }
}
