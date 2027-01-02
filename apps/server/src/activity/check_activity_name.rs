use super::constants::MAX_ACTIVITY_NAME_LENGTH;
use crate::validation::is_blank::is_blank;
use crate::validation::is_hidden_letter::is_hidden_letter;
use crate::validation::require_at_most::require_at_most;

/// Why `name` can't be `field`, a name or an id of a session, an agent or a tool: nothing of it shows,
/// it is too long, or it holds letters that don't show and would let it pass for another.
pub fn check_activity_name(field: &str, name: &str) -> Result<(), String> {
    if is_blank(name) {
        return Err(format!("{field}: must not be empty"));
    }
    require_at_most(field, name, MAX_ACTIVITY_NAME_LENGTH)?;
    if name
        .chars()
        .any(|letter| is_hidden_letter(letter) || (letter.is_whitespace() && letter != ' '))
    {
        return Err(format!("{field}: must hold only letters that show"));
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::check_activity_name;

    #[test]
    fn takes_the_names_claude_code_gives_its_sessions_agents_and_tools() {
        for name in [
            "464ad7ab-6e26-41d1-9db0-4e95d76d6a2e",
            "superpowers:code-reviewer",
            "mcp__office__propose_agent",
            "Ləman the reviewer",
            "constructor",
        ] {
            assert_eq!(check_activity_name("agent_type", name), Ok(()));
        }
    }

    #[test]
    fn refuses_a_name_that_is_empty_too_long_or_holds_letters_that_do_not_show() {
        for name in ["", " ", "\u{200b}", "a\nb", "a\u{202e}b", "a\u{1b}[31m", "a\u{2028}b"] {
            assert!(check_activity_name("agent_type", name).is_err(), "{name:?}");
        }
        assert_eq!(check_activity_name("agent_type", &"ə".repeat(200)), Ok(()));
        assert!(check_activity_name("agent_type", &"ə".repeat(201)).is_err());
    }
}
