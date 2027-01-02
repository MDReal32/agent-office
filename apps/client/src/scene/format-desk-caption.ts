import type { Occupant } from "@agent-office/api";

import { formatDeskName } from "./format-desk-name";
import { formatOccupantName } from "./format-occupant-name";
import { withoutRepository } from "./without-repository";

/**
 * The small line above a desk's name. In a room departments share, such as management or engineering,
 * whose sign names no department, it is the department and the role (`PO proxy` over `Rashad`,
 * `QA e2e` over `Murad`); in a department's own room only the role (`engineer` over `Elvin`). Anyone
 * without a person shows their role as their name, so it isn't repeated here. The sign names the
 * repository an agent of a home belongs to.
 */
export const formatDeskCaption = (seated: Occupant) => {
  const occupant = withoutRepository(seated);
  if (occupant.department && occupant.department !== occupant.roomId) {
    return formatOccupantName(occupant);
  }

  return occupant.person ? formatDeskName(occupant) : null;
};
