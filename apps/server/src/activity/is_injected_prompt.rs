use super::constants::SESSION_MESSAGE_PREFIX;

/// Whether Claude Code put a prompt into a session without anyone writing it: another session's
/// message, or a tagged notice such as `<task-notification>`, as
/// `^\s*(?:<[a-z][\w-]*[\s>]|Another Claude session sent a message:)` matches them. These are neither
/// the founder's words nor the session's assignment.
pub fn is_injected_prompt(prompt: &str) -> bool {
    let prompt = prompt.trim_start();
    if prompt.starts_with(SESSION_MESSAGE_PREFIX) {
        return true;
    }
    let Some(tag) = prompt.strip_prefix('<') else {
        return false;
    };
    if !tag.starts_with(|first: char| first.is_ascii_lowercase()) {
        return false;
    }
    let after_name =
        tag.trim_start_matches(|letter: char| letter.is_ascii_alphanumeric() || letter == '_' || letter == '-');

    after_name.starts_with(|next: char| next.is_whitespace() || next == '>')
}

#[cfg(test)]
mod tests {
    use super::is_injected_prompt;

    #[test]
    fn tells_a_notice_or_another_session_message_from_the_founder_words() {
        assert!(is_injected_prompt("<task-notification>\n<task-id>agent-1</task-id>"));
        assert!(is_injected_prompt("  <agent-message from=\"a\">Report</agent-message>"));
        assert!(is_injected_prompt("Another Claude session sent a message:\nHi"));
        assert!(!is_injected_prompt("Fix the labels"));
        assert!(!is_injected_prompt("<Button> looks off"));
        assert!(!is_injected_prompt("<task"));
    }
}
