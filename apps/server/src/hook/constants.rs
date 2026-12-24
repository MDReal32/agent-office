use std::time::Duration;

/// The hook gives up on an office that doesn't answer in time, so a hung office never piles up
/// background processes.
pub const POST_TIMEOUT: Duration = Duration::from_secs(2);

/// Where the plugin's script puts the office's key, since other programs can read a command line.
pub const HOOK_KEY_VARIABLE: &str = "AGENT_OFFICE_HOOK_KEY";

/// The fields the office reads of every hook event.
pub const ACTIVITY_FIELDS: [&str; 9] = [
    "hook_event_name",
    "session_id",
    "prompt_id",
    "agent_id",
    "agent_type",
    "prompt",
    "tool_name",
    "tool_use_id",
    "last_assistant_message",
];

/// The tool input fields the office reads: an Agent call's subagent and prompt, and a subagent's
/// handback message. File contents, commands and every other input stay on this machine's disk only.
pub const TOOL_INPUT_FIELDS: [&str; 4] = ["subagent_type", "prompt", "description", "message"];

/// The input fields of a task list tool the office reads, the list's steps and their changes. They are
/// read from those tools only, never from another tool whose input has a field of the same name.
pub const PLAN_INPUT_FIELDS: [&str; 5] = ["items", "advance", "done", "start", "todos"];

/// How much of a session's transcript, from its end, is searched for what it last said. A transcript
/// grows to tens of megabytes, and the text sits a few entries from the end.
pub const TRANSCRIPT_TAIL_BYTES: u64 = 2_000_000;

/// How much of it is searched for a prompt, whose entry holds its images: the most images the office
/// keeps, each as long as it may be, and some room.
pub const PROMPT_TAIL_BYTES: u64 = 24_000_000;

/// How long the hook waits for Claude Code to write the prompt to the transcript, and how often it
/// looks, since the hook runs beside it.
pub const PROMPT_ENTRY_WAIT: Duration = Duration::from_secs(2);

pub const PROMPT_ENTRY_POLL: Duration = Duration::from_millis(100);

pub const PROMPT_EVENT: &str = "UserPromptSubmit";

pub const TOOL_EVENT: &str = "PreToolUse";
