use std::time::Duration;

pub const CLAUDE_EXECUTABLE: &str = "claude";

/// The Claude Code whose stream-json protocol the office is made for and tested against.
pub const CLAUDE_CODE_VERSION: &str = "2.1.353";

pub const CLAUDE_CODE_RELEASES_URL: &str = "https://downloads.claude.ai/claude-code-releases";

/// The folder of the office's Claude Code versions, inside its folder in the person's home.
pub const CLAUDE_CODE_DIRECTORY: &str = "claude";

pub const STREAM_JSON: &str = "stream-json";

/// Has Claude Code send every tool-use request that needs a person's OK back over stdin and stdout.
pub const PERMISSION_PROMPT_TOOL: &str = "stdio";

pub const CONTROL_REQUEST: &str = "control_request";

pub const CONTROL_RESPONSE: &str = "control_response";

pub const CONTROL_CANCEL_REQUEST: &str = "control_cancel_request";

pub const CAN_USE_TOOL: &str = "can_use_tool";

pub const MCP_MESSAGE: &str = "mcp_message";

pub const DEFAULT_PERMISSION_MODE: &str = "default";

/// How long Claude Code may take to end by itself once the office has let its session go. One that is
/// still in a turn by then, such as an answer that took too long, is stopped.
pub const SESSION_CLOSE_GRACE: Duration = Duration::from_secs(5);

/// Where Claude Code keeps its settings and sessions unless `CLAUDE_CONFIG_DIR` says otherwise.
pub const CLAUDE_CONFIG_DIRECTORY: &str = ".claude";

pub const CLAUDE_CONFIG_DIR_VARIABLE: &str = "CLAUDE_CONFIG_DIR";

pub const CLAUDE_PROJECTS_DIRECTORY: &str = "projects";

pub const SESSION_FILE_EXTENSION: &str = "jsonl";

/// Claude Code cuts a workspace's folder name for its sessions at this length and adds a hash.
pub const PROJECT_DIRECTORY_NAME_LIMIT: usize = 200;

/// The `subtype` of a turn's result when the turn did not fail.
pub const TURN_SUCCEEDED: &str = "success";

pub const ONE_OFF_DENIAL: &str = "This session may only use the tools it was started with.";

pub const GET_USAGE: &str = "get_usage";

pub const RATE_LIMIT_ERROR: &str = "rate_limit";

/// What a session is told once it goes on with its backup model, so it finishes the turn that reached the
/// limit.
pub const BACKUP_MODEL_PROMPT: &str = "Your model reached its limit, so you go on with your backup model. Carry on with what isn't finished or answered yet, without mentioning the change.";
