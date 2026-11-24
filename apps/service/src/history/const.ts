export const OFFICE_HISTORY_DIRECTORY = Symbol("OFFICE_HISTORY_DIRECTORY");

/**
 * Where the office keeps what must outlive a restart, under the workspace root. Git ignores it.
 */
export const HISTORY_DIRECTORY = ".claude/office/history";

export const CHAT_HISTORY_FILE = "chat.jsonl";

export const PM_SESSION_FILE = "pm-session.json";

/**
 * How many of the chat's last messages a restart brings back.
 */
export const CHAT_HISTORY_LIMIT = 1000;
