export const MAX_MESSAGE_LENGTH = 20_000;

/**
 * How often the event stream sends a `heartbeat` event, so a page can tell a quiet office from a dead
 * stream: the page's dev server proxy keeps a stream open after the service behind it dies.
 */
export const STREAM_HEARTBEAT_MS = 10_000;

export const HEARTBEAT_EVENT = "heartbeat";
