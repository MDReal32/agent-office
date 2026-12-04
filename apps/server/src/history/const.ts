import type { ChatImageMediaType } from "@agent-office/api";

/**
 * How many of the chat's last messages a restart brings back.
 */
export const CHAT_HISTORY_LIMIT = 1000;

export const CHAT_IMAGE_EXTENSION: Record<ChatImageMediaType, string> = {
  "image/png": "png",
  "image/jpeg": "jpg",
  "image/gif": "gif",
  "image/webp": "webp"
};

/**
 * An image's id: the SHA-256 of its bytes and its extension, so the same image is kept once and an id
 * can only name an image.
 */
export const CHAT_IMAGE_ID_PATTERN = new RegExp(`^[0-9a-f]{64}\\.(${Object.values(CHAT_IMAGE_EXTENSION).join("|")})$`);
