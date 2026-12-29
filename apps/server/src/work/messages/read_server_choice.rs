use super::constants::SERVER_PHRASES;
use super::read_words::read_words;
use crate::work::discord::server::server_choice::ServerChoice;

/// The owner's answer about a Discord server another office uses, when the message is one of them.
pub fn read_server_choice(text: &str) -> Option<ServerChoice> {
    let phrase = read_words(text).join(" ");

    SERVER_PHRASES
        .iter()
        .find(|(_, phrases)| phrases.contains(&phrase.as_str()))
        .map(|(choice, _)| *choice)
}

#[cfg(test)]
mod tests {
    use super::read_server_choice;
    use crate::work::discord::server::server_choice::ServerChoice;
    use crate::work::messages::constants::SERVER_PHRASES;

    #[test]
    fn knows_every_answer_in_any_case_and_with_signs() {
        for (choice, phrases) in SERVER_PHRASES {
            for &phrase in phrases {
                for text in [
                    phrase.to_owned(),
                    phrase.to_uppercase(),
                    format!("“{}!”", phrase.to_uppercase()),
                    format!("{phrase}, please."),
                ] {
                    assert_eq!(read_server_choice(&text), Some(choice), "{text}");
                }
            }
        }
    }

    #[test]
    fn knows_the_answers_in_three_languages() {
        for (text, choice) in [
            ("Continue here.", ServerChoice::ContinueHere),
            ("Use this server!", ServerChoice::ContinueHere),
            ("Продолжай здесь", ServerChoice::ContinueHere),
            ("BURADA DAVAM ET", ServerChoice::ContinueHere),
            ("New server?", ServerChoice::NewServer),
            ("Новый сервер", ServerChoice::NewServer),
            ("Yeni server.", ServerChoice::NewServer),
            ("Not this server!", ServerChoice::NotThisServer),
            ("НЕ ЭТОТ СЕРВЕР", ServerChoice::NotThisServer),
            ("Bu server yox", ServerChoice::NotThisServer),
        ] {
            assert_eq!(read_server_choice(text), Some(choice), "{text}");
        }
    }

    #[test]
    fn leaves_other_words_alone() {
        for text in [
            "continue",
            "davam et",
            "продолжай",
            "here",
            "server",
            "continue here with the shop",
            "a new server for the blog",
        ] {
            assert_eq!(read_server_choice(text), None, "{text}");
        }
    }
}
