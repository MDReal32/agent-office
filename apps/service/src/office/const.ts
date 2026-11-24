export const MAX_MESSAGE_LENGTH = 20_000;

/**
 * The largest request body the office reads, room for a message's images as base64.
 */
export const REQUEST_BODY_LIMIT = "25mb";

/**
 * An image's id is the hash of its bytes, so a page may keep it as long as it likes.
 */
export const CHAT_IMAGE_CACHE_CONTROL = "private, max-age=31536000, immutable";

/**
 * How often the event stream sends a `heartbeat` event, so a page can tell a quiet office from a dead
 * stream: the page's dev server proxy keeps a stream open after the service behind it dies.
 */
export const STREAM_HEARTBEAT_MS = 10_000;

export const HEARTBEAT_EVENT = "heartbeat";
