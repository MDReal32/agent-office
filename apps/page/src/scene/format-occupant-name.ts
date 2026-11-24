import type { Occupant } from "@example-org/office-api";

import { formatDeskName } from "./format-desk-name";
import { formatRoomName } from "./format-room-name";

/**
 * Names an occupant the way the departments sign their messages: `pm-coordinator` becomes
 * `PM coordinator` and `qa-e2e` becomes `QA e2e`. Anyone outside a department keeps their id, capitalized.
 */
export const formatOccupantName = (occupant: Occupant) => {
  const role = formatDeskName(occupant);
  if (role === occupant.id) {
    return formatRoomName(occupant.id);
  }

  return `${formatRoomName(occupant.roomId)} ${role.replaceAll("-", " ")}`;
};
