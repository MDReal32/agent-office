import { type FloorPlan, SESSION_DESK_PREFIX } from "@example-org/office-api";

import { PM_OCCUPANT } from "../../floor-plan/const";

/**
 * The agents a founder can address in the chat with `@<agent>`: every agent at a desk but PM, who
 * reads every message anyway, and the desks of Claude Code sessions outside the office.
 */
export const mentionableAgentIds = (plan: FloorPlan) =>
  plan.occupants
    .filter(({ id, kind }) => kind === "agent" && id !== PM_OCCUPANT.id && !id.startsWith(SESSION_DESK_PREFIX))
    .map(({ id }) => id);
