use std::time::Duration;

/// The tools a session starts a subagent with: `Agent`, and `Task` in Claude Code versions before it.
pub const SUBAGENT_TOOLS: [&str; 2] = ["Agent", "Task"];

/// The tool a subagent delivers its report through, whose message is the report rather than the
/// subagent's closing text.
pub const HANDBACK_TOOL: &str = "SubagentHandback";

/// The agent Claude Code starts when the Agent tool names none.
pub const DEFAULT_SUBAGENT: &str = "general-purpose";

/// The desktop app's task list tool.
pub const PLAN_TOOL: &str = "mcp__ccd_turn__update_plan";

/// The desktop app's wrap-up tool, which checks the task list off.
pub const WRAP_UP_TOOL: &str = "mcp__ccd_turn__wrap_up";

/// Claude Code's own todo tool.
pub const TODOS_TOOL: &str = "TodoWrite";

/// The most steps a task list may have.
pub const MAX_PLAN_ITEMS: usize = 50;

pub const SESSION_DESK_ID_LENGTH: usize = 8;

/// The longest text the hook may report, in UTF-16 code units as the page counts them.
pub const MAX_ACTIVITY_TEXT_LENGTH: usize = 20_000;

/// The longest a session's, an agent's or a tool's name or id may be.
pub const MAX_ACTIVITY_NAME_LENGTH: usize = 200;

/// How long a session with work under way may report nothing before the office takes it as gone, longer
/// than the ten minutes Claude Code lets a command run.
pub const SESSION_SILENCE_LIMIT: Duration = Duration::from_mins(15);

pub const SILENT_SESSIONS_CHECK_INTERVAL: Duration = Duration::from_mins(1);

/// The start of a message another Claude Code session sent into this one.
pub const SESSION_MESSAGE_PREFIX: &str = "Another Claude session sent a message:";
