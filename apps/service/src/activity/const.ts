import { OFFICE_EVENT, type OfficeEvent } from "@example-org/office-api";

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
 * The desktop app's task list tool, its wrap-up tool, which checks the list off, and Claude Code's own
 * todo tool.
 */
export const PLAN_TOOL = {
  plan: "mcp__ccd_turn__update_plan",
  wrapUp: "mcp__ccd_turn__wrap_up",
  todos: "TodoWrite"
} as const;

/**
 * The most steps a task list may have.
 */
export const MAX_PLAN_ITEMS = 50;

export const SESSION_DESK_ID_LENGTH = 8;

export const MAX_ACTIVITY_TEXT_LENGTH = 20_000;

/**
 * What Claude Code puts into a session as a prompt without anyone writing it: a subagent's or another
 * session's message, and a tagged notice such as `<task-notification>`. These are neither the
 * founder's words nor the session's assignment.
 */
export const INJECTED_PROMPT_PATTERN = /^\s*(?:<[a-z][\w-]*[\s>]|Another Claude session sent a message:)/;

/**
 * The activity a page that connects later still needs: who sits where, and what was said in each
 * session. A tool call or a finished turn only matters while it happens.
 */
export const KEPT_ACTIVITY_EVENTS = new Set<OfficeEvent["type"]>([
  OFFICE_EVENT.occupantArrived,
  OFFICE_EVENT.chatMessage,
  OFFICE_EVENT.planUpdated
]);
