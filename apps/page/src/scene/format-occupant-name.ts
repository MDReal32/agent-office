import { SESSION_DESK_PREFIX } from "@example-org/office-api";

import { ASSISTANT_ROLE } from "./const";
import { formatRoomName } from "./format-room-name";
import type { NamedOccupant } from "./types/named-occupant";

/**
 * Names an occupant the way the departments sign their messages: `pm-coordinator` becomes
 * `PM coordinator` and `qa-e2e` becomes `QA e2e`, and a session's desk is the `Assistant`. Anyone
 * outside a department keeps their id, capitalized.
 */
export const formatOccupantName = ({ id, department }: Pick<NamedOccupant, "id" | "department">) => {
  if (id.startsWith(SESSION_DESK_PREFIX)) {
    return formatRoomName(ASSISTANT_ROLE);
  }

  const prefix = `${department}-`;
  if (!department || !id.startsWith(prefix)) {
    return formatRoomName(id);
  }

  return `${formatRoomName(department)} ${id.slice(prefix.length).replaceAll("-", " ")}`;
};
