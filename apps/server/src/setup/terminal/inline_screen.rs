use std::io::{Result, Stdout, stdout};
use std::sync::mpsc::Sender;
use std::time::Duration;

use ratatui::backend::CrosstermBackend;
use ratatui::crossterm::event::{DisableBracketedPaste, EnableBracketedPaste, Event, KeyEventKind, poll, read};
use ratatui::crossterm::execute;
use ratatui::crossterm::terminal::{disable_raw_mode, enable_raw_mode};
use ratatui::text::{Line, Text};
use ratatui::{Terminal, TerminalOptions, Viewport};

use super::end_with_terminal::end_with_terminal;

/// A few rows under the terminal's last line, redrawn as the person types. It leaves nothing behind
/// when it closes, and gives the terminal back as it was.
pub struct InlineScreen {
    terminal: Option<Terminal<CrosstermBackend<Stdout>>>,
    /// Ends the program with its terminal for as long as the screen is open.
    _watched: Sender<()>,
}

impl InlineScreen {
    pub fn open(rows: u16) -> Result<Self> {
        enable_raw_mode()?;
        let mut screen = Self {
            terminal: None,
            _watched: end_with_terminal(),
        };
        execute!(stdout(), EnableBracketedPaste)?;
        let options = TerminalOptions {
            viewport: Viewport::Inline(rows),
        };
        screen.terminal = Some(Terminal::with_options(CrosstermBackend::new(stdout()), options)?);

        Ok(screen)
    }

    /// Draws what `view` answers for the terminal's width: the lines, and the cursor's column and row
    /// among them, or None to hide it.
    pub fn draw(&mut self, view: impl Fn(u16) -> (Vec<Line<'static>>, Option<(u16, u16)>)) -> Result<()> {
        let Some(terminal) = &mut self.terminal else {
            return Ok(());
        };
        terminal.draw(|frame| {
            let area = frame.area();
            let (lines, cursor) = view(area.width);
            frame.render_widget(Text::from(lines), area);
            if let Some((column, row)) = cursor.filter(|(_, row)| *row < area.height) {
                frame.set_cursor_position((area.x + column, area.y + row));
            }
        })?;

        Ok(())
    }

    /// The next key, paste or resize. A key's release, which Windows also reports, is left out.
    pub fn read_event(&self) -> Result<Event> {
        loop {
            match read()? {
                Event::Key(key) if key.kind == KeyEventKind::Release => {}
                event => return Ok(event),
            }
        }
    }

    pub fn has_event(&self) -> Result<bool> {
        poll(Duration::ZERO)
    }

    fn erase(&mut self) -> Result<()> {
        let Some(terminal) = &mut self.terminal else {
            return Ok(());
        };
        let top = terminal.get_frame().area().as_position();
        terminal.clear()?;
        terminal.set_cursor_position(top)?;

        terminal.show_cursor()
    }
}

impl Drop for InlineScreen {
    fn drop(&mut self) {
        self.erase().ok();
        execute!(stdout(), DisableBracketedPaste).ok();
        disable_raw_mode().ok();
    }
}
