import { FOUNDER_DESK_PREFIX, type Occupant, SESSION_DESK_PREFIX } from "@example-org/office-api";

import { addTarget } from "./add-target";
import { ASSISTANT_ROLE } from "./const";
import { splitAgentTarget } from "./split-agent-target";

/**
 * A department agent's desk shows only its role, since the room sign or the desk's department caption
 * already names the department and a role made for a target adds it in brackets (`assistant (store)`), a session's desk shows the assistant's role, and a founder's desk the
 * name they signed in as. Anyone else shows their id.
 */
export const formatDeskName = ({ id, department }: Occupant) => {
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
