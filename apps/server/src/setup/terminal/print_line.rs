use std::io::{Stdout, Write};

use ratatui::backend::IntoCrossterm;
use ratatui::crossterm::QueueableCommand;
use ratatui::crossterm::style::{ContentStyle, PrintStyledContent, StyledContent};
use ratatui::text::Line;

/// Prints a line that stays in the terminal, between two questions.
pub fn print_line(output: &mut Stdout, line: &Line<'_>) -> std::io::Result<()> {
    for span in &line.spans {
        let style: ContentStyle = line.style.patch(span.style).into_crossterm();
        output.queue(PrintStyledContent(StyledContent::new(style, &span.content)))?;
    }
    writeln!(output)?;

    output.flush()
}
