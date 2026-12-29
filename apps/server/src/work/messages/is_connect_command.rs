const CONNECT_WORDS: [&str; 5] = ["connect", "/connect", "подключи", "подключить", "qoş"];

const ADD_WORDS: [&str; 5] = ["add", "/add", "добавь", "добавить", "əlavə"];

const PLACE_WORDS: [&str; 7] = ["to", "in", "into", "office", "к", "в", "офис"];

const FILLER_WORDS: [&str; 9] = [
    "please",
    "pls",
    "the",
    "my",
    "our",
    "repo",
    "repository",
    "репозиторий",
    "пожалуйста",
];

const NO_NAMES: [&str; 8] = ["it", "this", "that", "them", "all", "everything", "me", "us"];

/// Whether a message only wants a repository in the office, such as “connect shop” or “add shop to the
/// office”. “add shop” alone may be any wish, so it isn't one.
pub fn is_connect_command(text: &str) -> bool {
    let words: Vec<&str> = text
        .split_whitespace()
        .map(|word| word.trim_matches(|letter: char| "“”\"'`.,!?".contains(letter)))
        .filter(|word| !word.is_empty() && !FILLER_WORDS.contains(&word.to_lowercase().as_str()))
        .collect();
    let [first, name, place @ ..] = words.as_slice() else {
        return false;
    };
    let first = first.to_lowercase();
    let names_office = place.len() == 2
        && place
            .iter()
            .all(|word| PLACE_WORDS.contains(&word.to_lowercase().as_str()));
    let is_wanted = (CONNECT_WORDS.contains(&first.as_str()) && (place.is_empty() || names_office))
        || (ADD_WORDS.contains(&first.as_str()) && names_office);
    let is_name = name
        .chars()
        .all(|letter| letter.is_ascii_alphanumeric() || "-_./:@".contains(letter));

    is_wanted && is_name && !NO_NAMES.contains(&name.to_lowercase().as_str())
}

#[cfg(test)]
mod tests {
    use super::is_connect_command;

    #[test]
    fn hears_that_the_owner_wants_a_repository() {
        for text in [
            "connect shop",
            "Connect shop.",
            "/connect shop",
            "pls connect the shop repo",
            "connect shop to the office",
            "add shop to office",
            "подключи shop",
            "connect https://github.com/example-org/shop.git",
        ] {
            assert!(is_connect_command(text), "{text}");
        }
    }

    #[test]
    fn leaves_every_other_wish_alone() {
        for text in [
            "connect",
            "connect it",
            "add shop",
            "add a wish list to the shop",
            "connect the shop to stripe",
            "what happens if I connect shop",
            "shop",
        ] {
            assert!(!is_connect_command(text), "{text}");
        }
    }
}
