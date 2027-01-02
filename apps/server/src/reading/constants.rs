/// The tool whose files count as opened.
pub const READ_TOOL: &str = "Read";

/// The read and search calls a run is counted for.
pub const COUNTED_CALLS: [&str; 4] = [READ_TOOL, "Grep", "Glob", "Bash"];

/// How many days back `agent-office reading` looks when it isn't told.
pub const DEFAULT_DAYS: u32 = 30;

pub const HOURS_PER_DAY: i64 = 24;

pub const NO_BUILDER_RUNS: &str = "No builder runs of this office are kept in Claude Code's transcripts.";
