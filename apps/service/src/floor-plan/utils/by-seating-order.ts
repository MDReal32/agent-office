import type { Occupant } from "@example-org/office-api";

import { SEATING_ORDER_OF_DEPARTMENT } from "../const";

const seatingRank = ({ department }: Occupant) => {
  const rank = SEATING_ORDER_OF_DEPARTMENT.indexOf(department ?? "");
  return rank === -1 ? SEATING_ORDER_OF_DEPARTMENT.length : rank;
};

/**
 * Sorts occupants so each department in a shared room sits together, keeping everyone else in the
 * order they came.
 */
export const bySeatingOrder = (first: Occupant, second: Occupant) => seatingRank(first) - seatingRank(second);
