/// How often the office tries its own part of a step before it parks the task.
pub const OFFICE_TRIES: u32 = 12;

/// How long the office waits after its own part failed once; twice as long after each next time.
pub const OFFICE_FAILURE_PAUSE: i64 = 5 * 60;

pub const OFFICE_FAILURE_PAUSE_LIMIT: i64 = 60 * 60;

/// How often the tester may send a feature back before it is parked.
pub const TEST_ROUND_LIMIT: u32 = 6;

/// How often the office looks whether alpha runs the commit under test.
pub const ALPHA_POLL: i64 = 30;

/// How many tasks the colleagues' talk may add to one feature.
pub const GAP_LIMIT: usize = 5;

pub const LOCAL_SITES: [&str; 3] = ["localhost", "127.0.0.1", "[::1]"];

/// The branch of a clone whose commits nobody keeps.
pub const READING_BRANCH: &str = "office/reading";

pub const REPORT_UNREADABLE: &str = "The report isn't in the form that was asked for. Give the whole answer again.";

pub const NOTHING_CHANGED: &str = "Your branch changes nothing. Do the task; if it is truly done already or nothing is wrong, end again with the same answer and say in `summary` how you made sure.";

pub const APP_NOT_USED: &str = "You reported a pass without using the app itself. Work the feature in the app as a person would, then answer again.";

pub const NO_BUGS_NAMED: &str = "You didn't pass the feature, but named no bug. Report each bug with its steps, what you expected and what happened.";
