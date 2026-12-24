use ratatui::style::{Color, Modifier, Style};

/// The frame's colours, from the terminal's own palette, so they follow its theme.
pub const FRAME: Style = Style::new().fg(Color::DarkGray);

pub const ACTIVE: Style = Style::new().fg(Color::Cyan);

pub const DONE: Style = Style::new().fg(Color::Green);

pub const INFO: Style = Style::new().fg(Color::Blue);

pub const WARNING: Style = Style::new().fg(Color::Yellow);

pub const STOPPED: Style = Style::new().fg(Color::Red);

pub const TITLE: Style = Style::new().add_modifier(Modifier::BOLD);

pub const DIMMED: Style = Style::new().add_modifier(Modifier::DIM);
