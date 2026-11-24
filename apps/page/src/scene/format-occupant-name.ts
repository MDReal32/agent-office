import type { Occupant } from "@example-org/office-api";

import { formatRoomName } from "./format-room-name";

/**
 * Names an occupant the way the departments sign their messages: `pm-coordinator` becomes
 * `PM coordinator` and `qa-e2e` becomes `QA e2e`. Anyone outside a department keeps their id, capitalized.
 */
export const formatOccupantName = ({ id, department }: Occupant) => {
  const prefix = `${department}-`;
  if (!department || !id.startsWith(prefix)) {
    return formatRoomName(id);
  }

  return `${formatRoomName(department)} ${id.slice(prefix.length).replaceAll("-", " ")}`;
};
