/// How many past events a page that connects late is sent first. The office keeps no history beyond
/// this until it stores its event log.
pub const EVENT_REPLAY_LIMIT: usize = 2000;

/// How many past events of the sessions outside the office it is sent besides, a limit of their own so
/// their busy talk never pushes the office's own chat out.
pub const OUTSIDE_EVENT_REPLAY_LIMIT: usize = 500;

/// How many events a connected page may fall behind before it misses some.
pub const LIVE_EVENT_CAPACITY: usize = 4096;
