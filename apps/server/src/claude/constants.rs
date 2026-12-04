pub const CLAUDE_EXECUTABLE: &str = "claude";

pub const STREAM_JSON: &str = "stream-json";

/// Has Claude Code send every tool-use request that needs a person's OK back over stdin and stdout.
pub const PERMISSION_PROMPT_TOOL: &str = "stdio";

pub const CONTROL_REQUEST: &str = "control_request";

pub const CONTROL_RESPONSE: &str = "control_response";

pub const CONTROL_CANCEL_REQUEST: &str = "control_cancel_request";

pub const CAN_USE_TOOL: &str = "can_use_tool";

/// Where Claude Code keeps its settings and sessions unless `CLAUDE_CONFIG_DIR` says otherwise.
pub const CLAUDE_CONFIG_DIRECTORY: &str = ".claude";

pub const CLAUDE_CONFIG_DIR_VARIABLE: &str = "CLAUDE_CONFIG_DIR";

pub const CLAUDE_PROJECTS_DIRECTORY: &str = "projects";

pub const SESSION_FILE_EXTENSION: &str = "jsonl";

/// Claude Code cuts a workspace's folder name for its sessions at this length and adds a hash.
pub const PROJECT_DIRECTORY_NAME_LIMIT: usize = 200;
