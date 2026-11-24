import { OFFICE_EVENT, type OfficeEvent } from "@example-org/office-api";

import { PM_OCCUPANT } from "../floor-plan/const";
import type { SessionLead } from "./types/session-lead";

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

/**
 * PM leads the office's own session and talks in the chat with PM, whose conversation id is null.
 */
export const PM_LEAD: SessionLead = { actorId: PM_OCCUPANT.id, conversationId: null };
