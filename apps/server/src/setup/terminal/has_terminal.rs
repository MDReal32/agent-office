use std::io::{IsTerminal, stdin, stdout};

/// Whether someone can be asked: questions are typed in one terminal stream and shown in the other.
pub fn has_terminal() -> bool {
    stdin().is_terminal() && stdout().is_terminal()
}
