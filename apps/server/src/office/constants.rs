use std::time::Duration;

/// How often the event stream sends a `heartbeat` event while it is quiet, so a page can tell a quiet
/// office from a dead stream: the page's dev server proxy keeps a stream open after the office behind
/// it dies.
pub const STREAM_HEARTBEAT: Duration = Duration::from_secs(10);

pub const HEARTBEAT_EVENT: &str = "heartbeat";

/// How long a founder's desk waits after their last event stream closes before it counts them away,
/// so a reload or a reconnect doesn't flicker them out and back.
pub const FOUNDER_AWAY_GRACE: Duration = Duration::from_secs(10);

/// An image's id is the hash of its bytes, so a page may keep it as long as it likes.
pub const CHAT_IMAGE_CACHE_CONTROL: &str = "private, max-age=31536000, immutable";
