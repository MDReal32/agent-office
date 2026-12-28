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

/// How much of why the checks can't run the owner reads.
pub const CHECKS_REASON_LENGTH: usize = 800;

pub const LOCAL_SITES: [&str; 3] = ["localhost", "127.0.0.1", "[::1]"];

/// The branch of a clone whose commits nobody keeps.
pub const READING_BRANCH: &str = "office/reading";

pub const REPORT_UNREADABLE: &str = "The report isn't in the form that was asked for. Give the whole answer again.";

pub const NOTHING_CHANGED: &str = "Your branch changes nothing. Do the task; if it is truly done already or nothing is wrong, end again with the same answer and say in `summary` how you made sure.";

pub const MAYBE_THERE_BY_NOW: &str = "This was found missing while other tasks of the feature were still under way. Look first whether it is there by now; if so, change nothing and say so.";

pub const CHECKS_NOT_RUN: &str = "You approved the change, but the project's checks didn't run, and reading alone doesn't merge anything. Find a way to run them. When they run now, answer `ran` in `checks`. If there is no way, answer `blocked` again and say in `checks_not_run` exactly what fails.";

pub const NO_REASON_NAMED: &str = "the reviewer didn't say what keeps them from running";

pub const APP_NOT_USED: &str = "You reported a pass without using the app itself. Work the feature in the app as a person would, then answer again. Or, when it gives a person nothing to press, type or choose, such as a text on a page: open it in the browser and write what you saw there into `only_to_look_at`, which you left empty.";

pub const NO_BUGS_NAMED: &str = "You didn't pass the feature, but named no bug. Report each bug with its steps, what you expected and what happened.";

/// How many runs in a row may end because their time was up before the owner looks at the task.
pub const LONG_RUNS_BEFORE_PARKING: u32 = 40;
