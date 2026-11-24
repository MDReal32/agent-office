import { OFFICE_EVENT, type OfficeEvent } from "@example-org/office-api";

/**
 * How many past events a page that connects late is sent first. The office keeps no history beyond
 * this until it stores its event log.
 */
export const EVENT_REPLAY_LIMIT = 2000;

/**
 * Events only the pages connected now need: a reply's streamed pieces, which its whole message
 * replaces, and which would otherwise push the chat out of the replay.
 */
export const LIVE_ONLY_EVENTS = new Set<OfficeEvent["type"]>([OFFICE_EVENT.chatDelta]);
