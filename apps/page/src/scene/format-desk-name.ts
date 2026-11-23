import type { Occupant } from "@example-org/office-api";

/**
 * A department agent is named `<department>-<role>` and its room already names the department, so its
 * desk shows only the role. Everyone else shows their whole id.
 */
export const formatDeskName = ({ id, roomId }: Occupant) => {
  const prefix = `${roomId}-`;
  return id.startsWith(prefix) ? id.slice(prefix.length) : id;
};
