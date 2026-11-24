/**
 * Set in the environment of the office's own PM session, whose work the office already sees through
 * the Agent SDK, so the hook skips it instead of drawing it twice.
 */
export const OFFICE_SESSION_MARKER = "EXAMPLE_OFFICE_SESSION";

export const DEFAULT_OFFICE_API_URL = "http://localhost:3506";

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
