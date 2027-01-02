use super::constants::DETAILS_OFFER;

/// The start of a text that is longer than `limit` characters, with an offer of the rest, and that
/// rest. It is cut between lines, or else between words.
pub fn cut_message(text: &str, limit: usize) -> (String, Option<String>) {
    let text = text.trim();
    if text.chars().count() <= limit {
        return (text.to_owned(), None);
    }
    let start: String = text
        .chars()
        .take(limit.saturating_sub(DETAILS_OFFER.chars().count()))
        .collect();
    let half = start.len() / 2;
    let end = ["\n", " "]
        .iter()
        .find_map(|gap| start.rfind(gap).filter(|&end| end > half))
        .unwrap_or(start.len());

    (
        format!("{}{DETAILS_OFFER}", text[..end].trim_end()),
        Some(text[end..].trim_start().to_owned()),
    )
}

#[cfg(test)]
mod tests {
    use super::cut_message;
    use crate::work::owner::constants::DETAILS_OFFER;

    #[test]
    fn leaves_a_short_text_alone() {
        assert_eq!(cut_message(" short ", 100), ("short".to_owned(), None));
    }

    #[test]
    fn cuts_a_long_one_between_its_lines_and_loses_nothing() {
        let text = "one əə\n".repeat(40);

        let (short, rest) = cut_message(&text, 200);
        let start = short.strip_suffix(DETAILS_OFFER).unwrap();

        assert!(short.chars().count() <= 200);
        assert!(start.ends_with("one əə"), "{start}");
        assert_eq!(format!("{start}\n{}", rest.unwrap()), text.trim());
    }
}
