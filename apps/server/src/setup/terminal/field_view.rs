use ratatui::text::{Line, Span};

use super::constants::{FRAME_END, FRAME_SIDE, GUTTER_WIDTH, SECRET_MASK, WARNING_MARK};
use super::field_window::field_window;
use super::paint::{ACTIVE, DIMMED, WARNING};
use super::question_lines::question_lines;
use super::text_field::TextField;
use super::wrap_text::wrap_text;
use crate::setup::question::Question;

/// A question with the field it is answered in.
pub struct FieldView<'a> {
    pub question: Question<'a>,
    pub field: &'a TextField,
    pub is_secret: bool,
    /// Shown in an empty field.
    pub placeholder: &'a str,
    /// What is wrong with the last answer.
    pub problem: Option<&'a str>,
}

impl FieldView<'_> {
    /// Its lines in a terminal `width` columns wide, and the cursor's column and row among them.
    pub fn lines(&self, width: u16) -> (Vec<Line<'static>>, (u16, u16)) {
        let inner_width = width.saturating_sub(GUTTER_WIDTH);
        let side = || Span::styled(format!("{FRAME_SIDE}  "), ACTIVE);
        let masked = vec![SECRET_MASK; self.field.characters().len()];
        let characters = if self.is_secret {
            &masked
        } else {
            self.field.characters()
        };
        let (shown, column) = field_window(characters, self.field.cursor(), inner_width);
        let shown = if shown.is_empty() {
            Span::styled(self.placeholder.to_owned(), DIMMED)
        } else {
            Span::raw(shown)
        };

        let mut lines = question_lines(self.question, width);
        let row = u16::try_from(lines.len()).unwrap_or(u16::MAX);
        lines.push(Line::from(vec![side(), shown]));
        if let Some(problem) = self.problem {
            let problem = wrap_text(&format!("{WARNING_MARK} {problem}"), inner_width);
            lines.extend(
                problem
                    .into_iter()
                    .map(|line| Line::from(vec![side(), Span::styled(line, WARNING)])),
            );
        }
        lines.push(Line::styled(FRAME_END, ACTIVE));

        (lines, (GUTTER_WIDTH + column, row))
    }
}

#[cfg(test)]
mod tests {
    use super::FieldView;
    use crate::setup::question::Question;
    use crate::setup::terminal::text_field::TextField;

    const QUESTION: Question<'static> = Question {
        title: "Client secret",
        hint: "Shown once.",
    };

    fn drawn(field: &str, is_secret: bool, problem: Option<&str>) -> (Vec<String>, (u16, u16)) {
        let field = TextField::new(field);
        let view = FieldView {
            question: QUESTION,
            field: &field,
            is_secret,
            placeholder: "Enter keeps the saved one",
            problem,
        };
        let (lines, cursor) = view.lines(40);

        (lines.iter().map(ToString::to_string).collect(), cursor)
    }

    #[test]
    fn shows_the_saved_answer_ready_to_edit() {
        let (lines, cursor) = drawn("github.com", false, None);

        assert_eq!(lines, ["◆  Client secret", "│  Shown once.", "│  github.com", "└"]);
        assert_eq!(cursor, (13, 2));
    }

    #[test]
    fn masks_a_secret_and_says_what_enter_does_with_a_saved_one() {
        assert_eq!(drawn("hunter2", true, None).0[2], "│  •••••••");
        assert_eq!(drawn("", true, None).0[2], "│  Enter keeps the saved one");
        assert_eq!(drawn("", true, None).1, (3, 2));
    }

    #[test]
    fn says_what_is_wrong_under_the_field_that_stays_open() {
        let (lines, _) = drawn("x", false, Some("Give the host alone, without a path."));

        assert_eq!(
            lines[2..],
            ["│  x", "│  ▲ Give the host alone, without a", "│  path.", "└"]
        );
    }
}
