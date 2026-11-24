import type { Occupant } from "@example-org/office-api";

/**
 * A department agent's desk shows only its role, since the room sign or the desk's department caption
 * already names the department. Anyone else shows their id.
 */
export const formatDeskName = ({ id, department }: Occupant) => {
  const prefix = `${department}-`;
  return department && id.startsWith(prefix) ? id.slice(prefix.length) : id;
};
