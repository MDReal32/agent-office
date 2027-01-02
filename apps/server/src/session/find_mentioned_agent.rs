use super::is_mention_character::is_mention_character;

/// The first agent a founder's message addresses with `@<agent>`, such as `devops-engineer` in
/// `@devops-engineer check the ports`, or None when it names none of `agent_ids`. A mention starts
/// the message or follows a space, and holds what an agent's id may: letters, digits, `_`, `-`, `.`
/// and the `:` of a plugin's agent. A full stop or colon ending the sentence after it is no part of
/// the id.
pub fn find_mentioned_agent(text: &str, agent_ids: &[String]) -> Option<String> {
    let mut previous: Option<char> = None;
    for (index, character) in text.char_indices() {
        let starts_mention = character == '@' && previous.is_none_or(char::is_whitespace);
        previous = Some(character);
        if !starts_mention {
            continue;
        }
        let rest = &text[index + 1..];
        let mention_length = rest
            .find(|letter: char| !is_mention_character(letter))
            .unwrap_or(rest.len());
        let agent_id = rest[..mention_length].trim_end_matches(['.', ':']);
        if agent_ids.iter().any(|known| known == agent_id) {
            return Some(agent_id.to_owned());
        }
    }

    None
}

#[cfg(test)]
mod tests {
    use super::find_mentioned_agent;

    fn agents() -> Vec<String> {
        ["devops-engineer", "superpowers:code-reviewer", "qa"]
            .map(str::to_owned)
            .to_vec()
    }

    #[test]
    fn finds_the_first_agent_the_message_addresses() {
        assert_eq!(
            find_mentioned_agent("@devops-engineer check the ports", &agents()),
            Some("devops-engineer".to_owned())
        );
        assert_eq!(
            find_mentioned_agent("ask @superpowers:code-reviewer, then @qa", &agents()),
            Some("superpowers:code-reviewer".to_owned())
        );
        assert_eq!(find_mentioned_agent("then ask @qa.", &agents()), Some("qa".to_owned()));
    }

    #[test]
    fn ignores_an_address_inside_a_word_or_of_an_unknown_agent() {
        assert_eq!(find_mentioned_agent("mail me@qa", &agents()), None);
        assert_eq!(find_mentioned_agent("@nobody look", &agents()), None);
        assert_eq!(find_mentioned_agent("@ qa", &agents()), None);
    }
}
