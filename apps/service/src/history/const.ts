import type { ChatImageMediaType } from "@example-org/office-api";

export const OFFICE_HISTORY_DIRECTORY = Symbol("OFFICE_HISTORY_DIRECTORY");

/**
 * Where the office keeps what must outlive a restart, under the workspace root. Git ignores it.
 */
export const HISTORY_DIRECTORY = ".claude/office/history";

export const CHAT_HISTORY_FILE = "chat.jsonl";

export const PM_SESSION_FILE = "pm-session.json";

/**
 * The Claude Code session of each agent the founder wrote to directly, by agent id.
 */
export const AGENT_SESSIONS_FILE = "agent-sessions.json";

/**
 * How many of the chat's last messages a restart brings back.
 */
export const CHAT_HISTORY_LIMIT = 1000;

/**
 * Where the images sent in the chat are kept, beside the chat, each named by its id.
 */
export const CHAT_IMAGES_DIRECTORY = "images";

export const CHAT_IMAGE_EXTENSION: Record<ChatImageMediaType, string> = {
  "image/png": "png",
  "image/jpeg": "jpg",
  "image/gif": "gif",
  "image/webp": "webp"
};

/**
 * An image's id: the SHA-256 of its bytes and its extension, so the same image is kept once and an id
 * can never reach outside the images folder.
 */
export const CHAT_IMAGE_ID_PATTERN = new RegExp(`^[0-9a-f]{64}\\.(${Object.values(CHAT_IMAGE_EXTENSION).join("|")})$`);
