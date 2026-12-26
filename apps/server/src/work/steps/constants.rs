use std::time::Duration;

/// How long a step may say nothing at all before it counts as hung. A single command of an agent's
/// takes at most ten minutes.
pub const STEP_SILENCE_LIMIT: Duration = Duration::from_mins(45);

/// How long a program an agent left running has to end by itself.
pub const PROGRAM_STOP_GRACE: Duration = Duration::from_secs(2);

pub const BROWSER_SERVER: &str = "browser";

pub const PHONE_SERVER: &str = "phone";

pub const BROWSER_TOOL_PREFIX: &str = "mcp__browser__browser_";

pub const PHONE_TOOL_PREFIX: &str = "mcp__phone__mobile_";

/// Runs code in the browser server itself, which is outside the agents' sandbox.
pub const REFUSED_BROWSER_TOOLS: [&str; 2] = ["run_code_unsafe", "install"];

pub const BROWSER_TOOLS_WITH_AN_ADDRESS: [&str; 2] = ["navigate", "tabs"];

/// What a person does in an app, as opposed to looking at it.
pub const BROWSER_ACTIONS: [&str; 7] = [
    "click",
    "type",
    "fill_form",
    "press_key",
    "select_option",
    "drag",
    "file_upload",
];

pub const PHONE_ACTIONS: [&str; 5] = [
    "click_on_screen_at_coordinates",
    "double_tap_on_screen",
    "long_press_on_screen_at_coordinates",
    "swipe_on_screen",
    "type_keys",
];

pub const BUILT_IN_TOOLS: [&str; 8] = ["Bash", "Read", "Edit", "Write", "Grep", "Glob", "WebFetch", "TodoWrite"];

/// Sent once to an agent that ends its step with its own question still open.
pub const CLOSE_QUESTION_PROMPT: &str = "Your question in the thread is still open. Read the thread, close the question with `decide`, one sentence for the decision and one for the reason, and then end with your whole answer again.";

pub const SAVE_PROMPT: &str = "The office has to stop now. Don't start anything else. Commit what you have on your branch, even when it isn't finished, and end with the answer `saved` and a note of what is done, what comes next and what you tried that failed.";
