use std::fmt::Display;

/// An amount with the noun that fits it: `one` after exactly 1, else `many`.
pub fn name_amount(amount: impl Display, one: &str, many: &str) -> String {
    let amount = amount.to_string();
    let noun = if amount == "1" { one } else { many };

    format!("{amount} {noun}")
}

#[cfg(test)]
mod tests {
    use super::name_amount;

    #[test]
    fn uses_the_singular_only_for_exactly_one() {
        assert_eq!(name_amount(1, "file", "files"), "1 file");
        assert_eq!(name_amount(1.0, "file", "files"), "1 file");
        assert_eq!(name_amount(1.5, "file", "files"), "1.5 files");
        assert_eq!(name_amount(0, "file", "files"), "0 files");
    }
}
