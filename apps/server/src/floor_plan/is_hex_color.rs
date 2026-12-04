/// Whether `color` is a `#rrggbb` hex colour, the digits in either case.
pub fn is_hex_color(color: &str) -> bool {
    color
        .strip_prefix('#')
        .is_some_and(|digits| digits.len() == 6 && digits.chars().all(|digit| digit.is_ascii_hexdigit()))
}

#[cfg(test)]
mod tests {
    use super::is_hex_color;

    #[test]
    fn accepts_six_hex_digits_after_a_hash_only() {
        assert!(is_hex_color("#c98e64"));
        assert!(is_hex_color("#C98E64"));
        assert!(!is_hex_color("c98e64"));
        assert!(!is_hex_color("#c98e6"));
        assert!(!is_hex_color("#c98e6g"));
    }
}
