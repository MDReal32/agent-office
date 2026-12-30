/// How many past events a page that connects late is sent first. The office keeps no history beyond
/// this until it stores its event log.
pub const EVENT_REPLAY_LIMIT: usize = 2000;

/// How many past events of the sessions outside the office it is sent besides, a limit of their own so
/// their busy talk never pushes the office's own chat out.
pub const OUTSIDE_EVENT_REPLAY_LIMIT: usize = 500;

/// What the id of the office's own work begins with, `OFFICE_WORK_PREFIX` in `@agent-office/api`. Its end
/// always comes with the id it began with, so it stays open while something else ends at the same desk.
pub const OFFICE_WORK_PREFIX: &str = "work-";

/// How many events a connected page may fall behind before it misses some.
pub const LIVE_EVENT_CAPACITY: usize = 4096;

/// For how many of those who worked the office remembers since when they do or don't. Sessions outside the office may
/// bring any number of them.
pub const WORK_CHANGES_KEPT: usize = 500;
