import { type FloorPlan, SESSION_DESK_PREFIX } from "@agent-office/api";

/**
 * The agents a founder can address in the chat with `@<agent>`: every agent at a desk but the
 * coordinator, who reads every message anyway, and the desks of Claude Code sessions outside the office.
 */
export const mentionableAgentIds = (plan: FloorPlan) =>
  plan.occupants
    .filter(({ id, kind }) => kind === "agent" && id !== plan.coordinator && !id.startsWith(SESSION_DESK_PREFIX))
    .map(({ id }) => id);
