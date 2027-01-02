import { type Occupant, SESSION_DESK_PREFIX } from "@agent-office/api";

import { formatPersonName } from "../../scene/format-person-name";
import { MAX_MENTION_CANDIDATES } from "./const";

/**
 * The agents the founder can address with `@`, whose id or person's name contains what follows the
 * `@` so far: every agent at a desk but the coordinators, who have chats of their own, and the desks
 * of Claude Code sessions.
 */
export const listMentionCandidates = (occupants: Occupant[], coordinator: string, query: string) => {
  const wanted = query.toLowerCase();

  return occupants
    .filter(
      ({ id, kind, coordination }) =>
        kind === "agent" && id !== coordinator && !coordination && !id.startsWith(SESSION_DESK_PREFIX)
    )
    .filter(
      occupant =>
        occupant.id.toLowerCase().includes(wanted) || formatPersonName(occupant).toLowerCase().includes(wanted)
    )
    .slice(0, MAX_MENTION_CANDIDATES);
};
