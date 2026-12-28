use std::process::exit;
use std::sync::mpsc::{RecvTimeoutError, Sender, channel};
use std::thread;

use super::constants::{TERMINAL_CHECK_INTERVAL, TERMINAL_GONE_EXIT_CODE};
use super::is_terminal_gone::is_terminal_gone;

/// Ends the program once its terminal is gone, until the answer is dropped. The signal for that doesn't
/// always arrive, and `crossterm` then reads the closed terminal without a pause, forever, so nothing
/// after its `read` or `poll` would run.
pub fn end_with_terminal() -> Sender<()> {
    let (open, closed) = channel();
    thread::spawn(move || {
        while closed.recv_timeout(TERMINAL_CHECK_INTERVAL) == Err(RecvTimeoutError::Timeout) {
            if is_terminal_gone() {
                exit(TERMINAL_GONE_EXIT_CODE);
            }
        }
    });

    open
}
