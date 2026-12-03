/**
 * Set in the environment of the office's own sessions, whose work the office already sees through
 * the Agent SDK, so the hook skips them instead of drawing them twice.
 */
export const OFFICE_SESSION_MARKER = "AGENT_OFFICE_SESSION";

/**
 * The office's address, which overrides the one `agent-office setup` saved, as it does for the office.
 */
export const OFFICE_URL_VARIABLE = "AGENT_OFFICE_URL";

/**
 * Where the office saves its settings: its database at the workspace's root, the nearest folder
 * holding its config, and the setting that holds its address.
 */
export const OFFICE_CONFIG_FILE = ".claude/office/office.yml";

export const DATABASE_FILE_NAME = "agent-office.db";

export const OFFICE_URL_SETTING = "office_url";

export const DEFAULT_OFFICE_URL = "http://localhost:3500";

export const ACTIVITY_PATH = "/api/office/v1/activity";

/**
 * The hook gives up on an office that does not answer in time, so a hung office never piles up
 * background hook processes.
 */
export const POST_TIMEOUT_MS = 2000;

/**
 * Long texts are cut to the most the office accepts, `MAX_ACTIVITY_TEXT_LENGTH` in its activity
 * schema.
 */
export const MAX_TEXT_LENGTH = 20_000;

/**
 * How much of a session's transcript, from its end, is searched for what it last said. A transcript
 * grows to tens of megabytes, and the text sits a few entries from the end.
 */
export const TRANSCRIPT_TAIL_BYTES = 2_000_000;

/**
 * The input fields the office reads, from every hook event the settings send it.
 */
export const ACTIVITY_FIELDS = [
  "hook_event_name",
  "session_id",
  "prompt_id",
  "agent_id",
  "agent_type",
  "prompt",
  "tool_name",
  "tool_use_id",
  "last_assistant_message"
];

/**
 * The tool input fields the office reads: an Agent call's subagent and prompt, and a subagent's
 * handback message. File contents, commands and every other input stay on this machine's disk only.
 */
export const TOOL_INPUT_FIELDS = ["subagent_type", "prompt", "description", "message"];

/**
 * The tools a session keeps its task list with: the desktop app's plan and Claude Code's own todos.
 */
export const PLAN_TOOLS = ["mcp__ccd_turn__update_plan", "TodoWrite"];

/**
 * The input fields of a plan tool the office reads, the list's steps and their changes. They are
 * read from those tools only, never from another tool whose input has a field of the same name.
 */
export const PLAN_INPUT_FIELDS = ["items", "advance", "done", "start", "todos"];

/**
 * The image types the office keeps, `CHAT_IMAGE_MEDIA_TYPE` in `@agent-office/api`.
 */
export const PROMPT_IMAGE_MEDIA_TYPES = ["image/png", "image/jpeg", "image/gif", "image/webp"];

/**
 * The most images of one prompt the office keeps, and the longest base64 text of each, as
 * `MAX_MESSAGE_IMAGES` and `MAX_IMAGE_DATA_LENGTH` in `@agent-office/api` allow.
 */
export const MAX_PROMPT_IMAGES = 4;

export const MAX_IMAGE_DATA_LENGTH = 5 * 1024 * 1024;

/**
 * How long the hook waits for Claude Code to write the prompt to the transcript, and how often it
 * looks, since the hook runs in the background beside it.
 */
export const PROMPT_ENTRY_WAIT_MS = 2000;

export const PROMPT_ENTRY_POLL_MS = 100;
