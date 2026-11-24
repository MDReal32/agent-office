/**
 * The hook in `.claude/hooks/office-activity` posts every session's activity here.
 */
export const ACTIVITY_PATH = "activity";

export const ACTIVITY_EVENT = {
  promptSubmitted: "UserPromptSubmit",
  toolUsed: "PreToolUse",
  subagentStopped: "SubagentStop",
  turnStopped: "Stop",
  turnFailed: "StopFailure"
} as const;

/**
 * The tools a session starts a subagent with: `Agent`, and `Task` in Claude Code versions before it.
 */
export const SUBAGENT_TOOLS = ["Agent", "Task"];

/**
 * The tool a subagent delivers its report through, whose message is the report rather than the
 * subagent's closing text.
 */
export const HANDBACK_TOOL = "SubagentHandback";

/**
 * The agent Claude Code starts when the Agent tool names none.
 */
export const DEFAULT_SUBAGENT = "general-purpose";

/**
 * A session outside the office sits at a lobby desk named after the start of its id.
 */
export const SESSION_DESK_PREFIX = "session-";

export const SESSION_DESK_ID_LENGTH = 8;

export const MAX_ACTIVITY_TEXT_LENGTH = 20_000;
