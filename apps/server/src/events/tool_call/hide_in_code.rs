use crate::work::text::hide_secrets::{HIDDEN, is_secret_word, names_a_secret};

/// What may stand between a secret's name and the secret, beside the sign that parts them.
const PADDING: [char; 5] = ['"', '\'', '\\', '`', ' '];

/// Takes secrets out of a command or a piece of code, where quotes and signs stand around them: what
/// follows a secret's name, what comes with an address or as a bearer, and what looks like a key.
/// Rather too much is hidden than too little.
pub fn hide_in_code(text: &str) -> String {
    let mut told = String::new();
    let mut rest = text;
    while !rest.is_empty() {
        let length = rest.find(|letter| !is_of_word(letter)).unwrap_or(rest.len());
        if length == 0 {
            let sign = rest.chars().next().unwrap_or_default();
            told.push(sign);
            rest = &rest[sign.len_utf8()..];
            if told.ends_with("://")
                && let Some(host) = find_host(rest)
            {
                told.push_str(HIDDEN);
                rest = &rest[host..];
            }
            continue;
        }
        let (word, after) = rest.split_at(length);
        told.push_str(if is_secret_word(word) { HIDDEN } else { word });
        rest = after;
        if let Some(gap) = find_secret_after(word, rest) {
            told.push_str(&rest[..gap]);
            rest = &rest[gap..];
            if !rest.to_lowercase().starts_with("bearer ") {
                told.push_str(HIDDEN);
                rest = &rest[find_end(rest)..];
            }
        }
    }

    told
}

/// How far after a secret's name the secret begins, None when none follows.
fn find_secret_after(word: &str, rest: &str) -> Option<usize> {
    let is_flag = word.starts_with("--");
    if matches!(word, "-u" | "--user") {
        let start = rest.find(|letter| !PADDING.contains(&letter) && letter != '=')?;
        let person = &rest[start..];

        return person[..find_end(person)].contains(':').then_some(start);
    }
    let is_bearer = word.eq_ignore_ascii_case("bearer");
    if !is_bearer && !names_a_secret(word) {
        return None;
    }
    let start = rest.find(|letter| !PADDING.contains(&letter) && letter != ':' && letter != '=')?;
    let gap = &rest[..start];
    let is_parted = gap.contains([':', '=']) || ((is_flag || is_bearer) && gap.contains(' '));

    is_parted.then_some(start)
}

/// Where the host begins in an address that names a person and a password first.
fn find_host(address: &str) -> Option<usize> {
    let end = address.find(['/', ' ', '"', '\'', '?']).unwrap_or(address.len());

    address[..end].rfind('@')
}

fn find_end(text: &str) -> usize {
    text.find(|letter: char| letter.is_whitespace() || PADDING.contains(&letter) || ",;&)}]".contains(letter))
        .unwrap_or(text.len())
}

fn is_of_word(letter: char) -> bool {
    letter.is_alphanumeric() || matches!(letter, '-' | '_')
}

#[cfg(test)]
mod tests {
    use super::hide_in_code;

    #[test]
    fn hides_a_key_between_any_signs_and_leaves_code_alone() {
        assert_eq!(hide_in_code("f(\"Ab1Cd2Ef3Gh4Ij5Kl6Mn7Op8Qr9\")"), "f(\"[hidden]\")");
        assert_eq!(hide_in_code("say 'ghp_abcdefghijklmnop'"), "say '[hidden]'");
        for text in [
            "git show 3f2a9c1d3f2a9c1d3f2a9c1d3f2a9c1d3f2a9c1d:apps/server/src/main.rs",
            "grep -rn 'fn hash_token' src | head -5 && ls ~/.cargo",
            "curl http://localhost:3601/api/office/v1/limits?user=me@example.org",
        ] {
            assert_eq!(hide_in_code(text), text);
        }
    }
}
