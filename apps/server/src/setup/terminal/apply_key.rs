use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use super::key_outcome::KeyOutcome;
use super::text_field::TextField;

/// Edits the field as shells do, with the arrows, Home and End, and Ctrl+A, E, U and W. Escape or
/// Ctrl+C stops setup.
pub fn apply_key(field: &mut TextField, key: KeyEvent) -> KeyOutcome {
    let is_control = key.modifiers.contains(KeyModifiers::CONTROL);
    match key.code {
        KeyCode::Esc => return KeyOutcome::Stopped,
        KeyCode::Char('c' | 'd') if is_control => return KeyOutcome::Stopped,
        KeyCode::Enter => return KeyOutcome::Answered,
        KeyCode::Backspace => field.delete_before(),
        KeyCode::Delete => field.delete_after(),
        KeyCode::Left => field.move_left(),
        KeyCode::Right => field.move_right(),
        KeyCode::Home => field.move_to_start(),
        KeyCode::End => field.move_to_end(),
        KeyCode::Char('a') if is_control => field.move_to_start(),
        KeyCode::Char('e') if is_control => field.move_to_end(),
        KeyCode::Char('u') if is_control => field.delete_to_start(),
        KeyCode::Char('w') if is_control => field.delete_word_before(),
        KeyCode::Char(character) if !is_control || key.modifiers.contains(KeyModifiers::ALT) => {
            field.insert(character.encode_utf8(&mut [0; 4]));
        }
        _ => {}
    }

    KeyOutcome::Edited
}

#[cfg(test)]
mod tests {
    use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

    use super::apply_key;
    use crate::setup::terminal::key_outcome::KeyOutcome;
    use crate::setup::terminal::text_field::TextField;

    #[test]
    fn types_and_answers() {
        let mut field = TextField::new("");
        for character in "Org".chars() {
            let outcome = apply_key(&mut field, KeyEvent::new(KeyCode::Char(character), KeyModifiers::NONE));
            assert_eq!(outcome, KeyOutcome::Edited);
        }

        let outcome = apply_key(&mut field, KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));

        assert_eq!((field.text().as_str(), outcome), ("Org", KeyOutcome::Answered));
    }

    #[test]
    fn stops_on_escape_and_ctrl_c_and_types_no_control_character() {
        let mut field = TextField::new("org");

        let ignored = apply_key(&mut field, KeyEvent::new(KeyCode::Char('x'), KeyModifiers::CONTROL));
        let escaped = apply_key(&mut field, KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE));
        let interrupted = apply_key(&mut field, KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL));

        assert_eq!(field.text(), "org");
        assert_eq!(
            [ignored, escaped, interrupted],
            [KeyOutcome::Edited, KeyOutcome::Stopped, KeyOutcome::Stopped]
        );
    }
}
