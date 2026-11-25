export const OFFICE_API_PATH = "/api/office/v1";

export const RETRY_DELAY_MS = 2000;

/**
 * How long the event stream may stay silent before the page drops it and connects again. The office
 * service sends a heartbeat every ten seconds, so this is two and a half of them: silence this long
 * means the service behind the dev server's proxy has died while the proxy kept the stream open.
 */
export const STREAM_SILENCE_LIMIT_MS = 25_000;

export const SSE_EVENT_FIELD = "event:";
