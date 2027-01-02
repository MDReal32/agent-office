const SECRET_STARTS: [&str; 16] = [
    "sk-",
    "sk_",
    "pk_",
    "rk_",
    "ghp_",
    "gho_",
    "ghs_",
    "ghu_",
    "github_pat_",
    "glpat-",
    "xoxb-",
    "xoxp-",
    "AKIA",
    "AIza",
    "eyJ",
    "-----BEGIN",
];

const SECRET_NAMES: [&str; 6] = ["password", "passwd", "secret", "token", "api_key", "apikey"];

pub const HIDDEN: &str = "[hidden]";

/// Takes out what looks like a password, key or token before a text leaves this machine.
pub fn hide_secrets(text: &str) -> String {
    text.split('\n').map(hide_in_line).collect::<Vec<_>>().join("\n")
}

fn hide_in_line(line: &str) -> String {
    line.split(' ').map(hide_in_word).collect::<Vec<_>>().join(" ")
}

fn hide_in_word(word: &str) -> String {
    if let Some((name, value)) = word.split_once('=')
        && !value.is_empty()
        && !word.contains("://")
        && names_a_secret(name)
    {
        return format!("{name}={HIDDEN}");
    }
    let bare = word.trim_matches(|letter: char| !letter.is_alphanumeric() && letter != '-');
    if is_secret_word(bare) {
        return HIDDEN.to_owned();
    }

    word.to_owned()
}

/// Whether a name, such as a setting's or a field's, is one a secret goes by.
pub fn names_a_secret(name: &str) -> bool {
    let name = name.to_lowercase();

    SECRET_NAMES.iter().any(|secret| name.contains(secret))
}

pub fn is_secret_word(word: &str) -> bool {
    let starts_as_secret = word.len() >= 16 && SECRET_STARTS.iter().any(|start| word.starts_with(start));

    starts_as_secret || is_random(word)
}

/// A long run of letters of both cases and digits, which no word, commit or address is.
fn is_random(word: &str) -> bool {
    word.len() >= 24
        && word
            .chars()
            .all(|letter| letter.is_ascii_alphanumeric() || "._-+=".contains(letter))
        && word.chars().any(|letter| letter.is_ascii_uppercase())
        && word.chars().any(|letter| letter.is_ascii_lowercase())
        && word.chars().any(|letter| letter.is_ascii_digit())
}

#[cfg(test)]
mod tests {
    use super::hide_secrets;

    #[test]
    fn hides_what_looks_like_a_secret() {
        for (text, expected) in [
            ("the key is sk-ant-api03-abcdefghijkl.", "the key is [hidden]"),
            ("DB_PASSWORD=hunter2 is wrong", "DB_PASSWORD=[hidden] is wrong"),
            ("it printed Ab1Cd2Ef3Gh4Ij5Kl6Mn7Op8.Qr9", "it printed [hidden]"),
        ] {
            assert_eq!(hide_secrets(text), expected);
        }
    }

    #[test]
    fn leaves_words_commits_and_links_alone() {
        let text = "Ready: https://github.com/example-org/shop/pull/12\nat 3f2a9c1d3f2a9c1d3f2a9c1d3f2a9c1d3f2a9c1d, internationalization";

        assert_eq!(hide_secrets(text), text);
    }
}
