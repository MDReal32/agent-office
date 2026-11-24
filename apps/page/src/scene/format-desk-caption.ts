import type { Occupant } from "@example-org/office-api";

import { formatDeskDepartment } from "./format-desk-department";
import { formatDeskName } from "./format-desk-name";

/**
 * The small line above a desk's name: the department in a shared room, where each department has one
 * role and its room sign doesn't name it (`PO` over `Rashad`), and otherwise a person's role (`backend`
 * over `Orkhan`). Anyone without a person shows their role as their name, so it isn't repeated here.
 * The full role is in the desk panel and the chat; both on a label are wider than a desk.
 */
export const formatDeskCaption = (occupant: Occupant) => {
  const department = formatDeskDepartment(occupant);
  if (department || !occupant.person) {
    return department;
  }

  return formatDeskName(occupant);
};
