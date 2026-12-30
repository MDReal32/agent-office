import { FOUNDER_DESK_PREFIX, type Occupant, SESSION_DESK_PREFIX } from "@agent-office/api";

import { addTarget } from "./add-target";
import { ASSISTANT_ROLE } from "./const";
import { formatCoordination } from "./format-coordination";
import { splitAgentTarget } from "./split-agent-target";
import { withoutRepository } from "./without-repository";

/**
 * A department agent's desk shows only its role, since the room sign or the desk's department caption
 * already names the department, with a target in brackets (`assistant (store)`). A home's
 * coordinator shows what they coordinate, a session's desk
 * shows the assistant's role, and a founder's desk the name they signed in as. Anyone else shows
 * their id.
 */
export const formatDeskName = (occupant: Occupant) => {
  const { id, department, coordination } = withoutRepository(occupant);
  const coordinates = formatCoordination(coordination);
  if (coordinates) {
    return coordinates;
  }
  if (id.startsWith(SESSION_DESK_PREFIX)) {
    return ASSISTANT_ROLE;
  }
  if (id.startsWith(FOUNDER_DESK_PREFIX)) {
    return id.slice(FOUNDER_DESK_PREFIX.length);
  }

  const { base, target } = splitAgentTarget(id);
  const prefix = `${department}-`;
  return department && base.startsWith(prefix) ? addTarget(base.slice(prefix.length), target) : id;
};
