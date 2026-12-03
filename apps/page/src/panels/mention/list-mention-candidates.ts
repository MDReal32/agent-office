import { type Occupant, SESSION_DESK_PREFIX } from "@example-org/office-api";

import { formatPersonName } from "../../scene/format-person-name";
import { MAX_MENTION_CANDIDATES, PM_COORDINATOR_ID } from "./const";

/**
 * The agents the founder can address with `@`, whose id or person's name contains what follows the
 * `@` so far: every agent at a desk but PM, who reads every message anyway, and the desks of Claude
 * Code sessions.
 */
export const listMentionCandidates = (occupants: Occupant[], query: string) => {
  const wanted = query.toLowerCase();

  return occupants
    .filter(({ id, kind }) => kind === "agent" && id !== PM_COORDINATOR_ID && !id.startsWith(SESSION_DESK_PREFIX))
    .filter(
      occupant =>
        occupant.id.toLowerCase().includes(wanted) || formatPersonName(occupant).toLowerCase().includes(wanted)
    )
    .slice(0, MAX_MENTION_CANDIDATES);
};
