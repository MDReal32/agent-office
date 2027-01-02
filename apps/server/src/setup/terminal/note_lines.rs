use ratatui::text::{Line, Span};

use super::constants::{DONE_MARK, FRAME_SIDE, GUTTER_WIDTH};
use super::paint::{DONE, FRAME, TITLE};
use super::wrap_text::wrap_text;

/// The columns a note's box takes besides its text: the gutter, a space and its right side.
const BOX_WIDTH: u16 = GUTTER_WIDTH + 2;

/// A note's lines in a box under its title, no wider than `width`.
pub fn note_lines(title: &str, texts: &[String], width: u16) -> Vec<Line<'static>> {
    let texts: Vec<String> = texts
        .iter()
        .flat_map(|text| wrap_text(text, width.saturating_sub(BOX_WIDTH)))
        .collect();
    let columns = |text: &str| Span::raw(text).width();
    let inner_width = texts
        .iter()
        .map(|text| columns(text))
        .chain([columns(title) + 2])
        .max()
        .unwrap_or_default();

    let mut lines = vec![Line::from(vec![
        Span::styled(format!("{DONE_MARK}  "), DONE),
        Span::styled(title.to_owned(), TITLE),
        Span::styled(format!(" {}╮", "─".repeat(inner_width - columns(title))), FRAME),
    ])];
    lines.extend(texts.into_iter().map(|text| {
        let padding = " ".repeat(inner_width - columns(&text) + 1);
        Line::from(vec![
            Span::styled(format!("{FRAME_SIDE}  "), FRAME),
            Span::raw(text),
            Span::styled(format!("{padding}{FRAME_SIDE}"), FRAME),
        ])
    }));
    lines.push(Line::styled(format!("├{}╯", "─".repeat(inner_width + 3)), FRAME));

    lines
}

#[cfg(test)]
mod tests {
    use super::note_lines;

    fn drawn(texts: &[&str], width: u16) -> Vec<String> {
        let texts: Vec<String> = texts.iter().map(|text| (*text).to_owned()).collect();

        note_lines("GitHub App", &texts, width)
            .iter()
            .map(ToString::to_string)
            .collect()
    }

    #[test]
    fn draws_a_box_around_its_lines() {
        assert_eq!(
            drawn(&["Installed on  example-org"], 80),
            [
                "◇  GitHub App ───────────────╮",
                "│  Installed on  example-org │",
                "├────────────────────────────╯",
            ]
        );
    }

    #[test]
    fn stays_inside_a_narrow_terminal() {
        let lines = drawn(&["Callback URL  http://localhost:3500/ooauth2/callback/github"], 30);

        assert!(lines.iter().all(|line| line.chars().count() <= 30), "{lines:#?}");
    }
}
