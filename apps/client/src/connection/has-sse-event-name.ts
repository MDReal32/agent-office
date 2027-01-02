import { SSE_EVENT_FIELD } from "./const";

/**
 * Whether a frame is a named event, such as the service's `heartbeat`, rather than an office event,
 * which is always sent unnamed.
 */
export const hasSseEventName = (frame: string) => frame.split("\n").some(line => line.startsWith(SSE_EVENT_FIELD));
