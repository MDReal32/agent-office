use std::time::Duration;

/// What every line of the frame starts with, after its mark: `│  `.
pub const GUTTER_WIDTH: u16 = 3;

pub const FRAME_START: &str = "┌";

pub const FRAME_SIDE: &str = "│";

pub const FRAME_END: &str = "└";

pub const OPEN_MARK: &str = "◆";

pub const DONE_MARK: &str = "◇";

pub const STOPPED_MARK: &str = "■";

pub const INFO_MARK: &str = "●";

pub const SUCCESS_MARK: &str = "✔";

pub const WARNING_MARK: &str = "▲";

pub const PICKED_MARK: &str = "●";

pub const UNPICKED_MARK: &str = "○";

pub const SECRET_MASK: char = '•';

pub const SAVED_SECRET_HINT: &str = "Enter keeps the saved one";

/// Rows kept free under a field for what is wrong with its answer.
pub const PROBLEM_ROWS: u16 = 2;

pub const SPINNER: [&str; 10] = ["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"];

pub const SPINNER_STEP: Duration = Duration::from_millis(80);

/// How often an open question looks whether its terminal is still there.
pub const TERMINAL_CHECK_INTERVAL: Duration = Duration::from_secs(1);

/// What a shell reports for a program that ended with its terminal.
pub const TERMINAL_GONE_EXIT_CODE: i32 = 129;
