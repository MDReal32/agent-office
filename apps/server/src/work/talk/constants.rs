use std::time::Duration;

/// The MCP server that gives a step its feature's thread.
pub const THREAD_SERVER: &str = "thread";

pub const THREAD_TOOL_PREFIX: &str = "mcp__thread__";

pub const READ_BRIEF: &str = "read_brief";
pub const READ_THREAD: &str = "read_thread";
pub const READ_HANDOFFS: &str = "read_handoffs";
pub const SAY: &str = "say";
pub const ASK: &str = "ask";
pub const DECIDE: &str = "decide";
pub const SHARE_IDEA: &str = "share_idea";

/// How long one word in a thread may be, so that it fits a Discord message with its tag.
pub const WORD_LIMIT: usize = 1500;

/// How many of a thread's last messages an agent can read.
pub const SHOWN_MESSAGES: usize = 30;

/// How many characters of the colleagues' messages an agent is given with its work.
pub const SHOWN_LENGTH: usize = 8000;

/// What a colleague may use to look something up before it answers.
pub const REPLY_TOOLS: [&str; 3] = ["Read", "Grep", "Glob"];

pub const REPLY_TIMEOUT: Duration = Duration::from_mins(15);

/// How often a colleague's turn may fail before the others go on without it.
pub const TURN_TRIES: u32 = 3;

/// The owner's note about a question is known by this and the question's number.
pub const QUESTION_TOPIC: &str = "question-";

pub const NO_OPEN_QUESTION: &str = "You have no open question. What needs no answer goes into your report.";
