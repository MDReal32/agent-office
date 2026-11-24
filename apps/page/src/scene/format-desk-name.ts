import { type Occupant, SESSION_DESK_PREFIX } from "@example-org/office-api";

import { ASSISTANT_ROLE } from "./const";

/**
 * A department agent's desk shows only its role, since the room sign or the desk's department caption
 * already names the department, and a session's desk shows the assistant's role. Anyone else shows
 * their id.
 */
export const formatDeskName = ({ id, department }: Occupant) => {
  if (id.startsWith(SESSION_DESK_PREFIX)) {
    return ASSISTANT_ROLE;
  }

  const prefix = `${department}-`;
  return department && id.startsWith(prefix) ? id.slice(prefix.length) : id;
};
