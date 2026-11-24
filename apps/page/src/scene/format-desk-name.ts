import type { Occupant } from "@example-org/office-api";

import { formatOccupantName } from "./format-occupant-name";

/**
 * In a department's own room the sign already names the department, so the desk shows only the role.
 * In a room departments share, such as management, the desk shows the whole name. Anyone outside a
 * department shows their id.
 */
export const formatDeskName = (occupant: Occupant) => {
  const { id, roomId, department } = occupant;
  if (!department) {
    return id;
  }

  if (department !== roomId) {
    return formatOccupantName(occupant);
  }

  const prefix = `${department}-`;
  return id.startsWith(prefix) ? id.slice(prefix.length) : id;
};
