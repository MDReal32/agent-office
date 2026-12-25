/// Splits a text into parts of at most `limit` characters, between its lines where that is possible.
pub fn split_text(text: &str, limit: usize) -> Vec<String> {
    let mut parts = Vec::new();
    let mut part = String::new();
    for line in text.trim().split('\n') {
        let letters: Vec<char> = line.chars().collect();
        let pieces: Vec<String> = if letters.is_empty() {
            vec![String::new()]
        } else {
            letters.chunks(limit).map(|piece| piece.iter().collect()).collect()
        };
        for piece in pieces {
            if !part.is_empty() && part.chars().count() + 1 + piece.chars().count() > limit {
                parts.push(std::mem::take(&mut part));
            }
            if !part.is_empty() {
                part.push('\n');
            }
            part.push_str(&piece);
        }
    }
    parts.push(part);
    parts.retain(|part| !part.trim().is_empty());

    parts
}

#[cfg(test)]
mod tests {
    use super::split_text;

    #[test]
    fn splits_between_lines_and_only_then_inside_one() {
        assert_eq!(split_text("one\n\ntwo", 20), ["one\n\ntwo"]);
        assert_eq!(split_text("one\ntwo\nthree", 8), ["one\ntwo", "three"]);
        assert_eq!(split_text("əəəəəə", 4), ["əəəə", "əə"]);
        assert!(split_text(" \n", 4).is_empty());
    }
}
