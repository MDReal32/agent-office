use ratatui::text::{Line, Span};

use super::constants::{FRAME_SIDE, GUTTER_WIDTH, OPEN_MARK};
use super::paint::{ACTIVE, DIMMED, TITLE};
use super::wrap_text::wrap_text;
use crate::setup::question::Question;

/// An open question's first lines: its title, and its hint dimmed below.
pub fn question_lines(question: Question<'_>, width: u16) -> Vec<Line<'static>> {
    let mut lines = vec![Line::from(vec![
        Span::styled(format!("{OPEN_MARK}  "), ACTIVE),
        Span::styled(question.title.to_owned(), TITLE),
    ])];
    lines.extend(
        wrap_text(question.hint, width.saturating_sub(GUTTER_WIDTH))
            .into_iter()
            .map(|hint| {
                Line::from(vec![
                    Span::styled(format!("{FRAME_SIDE}  "), ACTIVE),
                    Span::styled(hint, DIMMED),
                ])
            }),
    );

    lines
}
