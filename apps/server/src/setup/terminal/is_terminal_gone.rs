/// Whether the terminal the questions are asked in was closed.
#[cfg(unix)]
pub fn is_terminal_gone() -> bool {
    use rustix::event::{PollFd, PollFlags, Timespec, poll};

    let input = std::io::stdin();
    let mut watched = [PollFd::new(&input, PollFlags::IN)];
    let at_once = Timespec::default();

    poll(&mut watched, Some(&at_once)).is_ok()
        && watched[0]
            .revents()
            .intersects(PollFlags::HUP | PollFlags::ERR | PollFlags::NVAL)
}

/// Windows ends a program with its console.
#[cfg(not(unix))]
pub fn is_terminal_gone() -> bool {
    false
}
