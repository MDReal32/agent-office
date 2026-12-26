use std::collections::HashSet;

use super::constants::{ALIKE_TEXTS, ALIKE_TITLES, EMPTY_WORDS};

const SHORTEST_WORD: usize = 3;

/// Whether two ideas, each as its title and text, look like the same one.
pub fn are_alike(one: (&str, &str), other: (&str, &str)) -> bool {
    let titles = (find_words(one.0), find_words(other.0));
    let shorter = titles.0.len().min(titles.1.len());
    let shared = titles.0.intersection(&titles.1).count();
    if shorter > 0 && share(shared, shorter) >= ALIKE_TITLES {
        return true;
    }
    let texts = (find_words(one.1), find_words(other.1));
    let all = texts.0.union(&texts.1).count();

    all > 0 && share(texts.0.intersection(&texts.1).count(), all) >= ALIKE_TEXTS
}

#[expect(clippy::cast_precision_loss, reason = "a text has few words")]
fn share(part: usize, whole: usize) -> f64 {
    part as f64 / whole as f64
}

fn find_words(text: &str) -> HashSet<String> {
    text.to_lowercase()
        .split(|character: char| !character.is_alphanumeric())
        .filter(|word| word.chars().count() >= SHORTEST_WORD && !EMPTY_WORDS.contains(word))
        .map(|word| word.trim_end_matches('s').to_owned())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::are_alike;

    #[test]
    fn knows_the_same_idea_in_other_words_from_another_one() {
        let dark = ("Dark mode", "A dark look for people who read at night.");

        assert!(are_alike(dark, ("Add a dark mode for the reader", "Something else.")));
        assert!(are_alike(
            dark,
            ("Night look", "A dark look for people who read by night.")
        ));
        assert!(!are_alike(
            dark,
            ("Gift cards", "People buy a card and send it to a friend.")
        ));
        assert!(!are_alike(("Search", ""), ("Reading list", "")));
    }
}
