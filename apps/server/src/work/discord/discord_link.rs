use std::sync::{Mutex, MutexGuard, PoisonError};

use super::constants::SHORT_BREAK;
use super::link_state::LinkState;

/// Whether the office is connected to Discord, and since when. A break of a few seconds, as Discord
/// makes every now and then, counts as none.
#[derive(Debug, Default)]
pub struct DiscordLink {
    state: Mutex<LinkState>,
}

impl DiscordLink {
    pub fn connect(&self, now: i64) {
        let mut state = self.lock();
        if state.is_connected {
            return;
        }
        state.is_connected = true;
        if state.lost_at.is_none_or(|lost_at| now - lost_at > SHORT_BREAK) {
            state.since = now;
        }
    }

    pub fn disconnect(&self, now: i64) {
        let mut state = self.lock();
        if state.is_connected {
            state.is_connected = false;
            state.lost_at = Some(now);
        }
    }

    /// When the connection that holds now began, or None without one.
    pub fn connected_since(&self) -> Option<i64> {
        let state = self.lock();

        state.is_connected.then_some(state.since)
    }

    pub fn note_channels(&self) {
        self.lock().knows_channels = true;
    }

    /// Whether the server's channels were made, or can't be made for now. What is sent before that would
    /// go to the owner's direct messages for want of a channel.
    pub fn knows_channels(&self) -> bool {
        self.lock().knows_channels
    }

    fn lock(&self) -> MutexGuard<'_, LinkState> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[cfg(test)]
mod tests {
    use super::DiscordLink;

    #[test]
    fn forgets_a_short_break_and_counts_a_long_one() {
        let link = DiscordLink::default();
        assert_eq!(link.connected_since(), None);

        link.connect(100);
        link.disconnect(200);
        assert_eq!(link.connected_since(), None);
        link.connect(230);
        assert_eq!(link.connected_since(), Some(100));

        link.disconnect(300);
        link.connect(400);
        assert_eq!(link.connected_since(), Some(400));
    }
}
