use std::io::IsTerminal;

/// Prints the office's log on its output, in colour in a terminal.
pub fn start_logging() {
    tracing_subscriber::fmt()
        .with_target(false)
        .with_ansi(std::io::stdout().is_terminal())
        .init();
}
