import type { Occupant } from "@agent-office/api";

import type { FloorPlanLayout } from "../types/floor-plan-layout";

/**
 * Sorts occupants so each department in a shared room sits together, in the order the layout lists
 * them, keeping everyone else in the order they came.
 */
export const bySeatingOrder = ({ rooms }: FloorPlanLayout) => {
  const seatingOrder = Object.values(rooms).flat();
  const seatingRank = ({ department }: Occupant) => {
    const rank = seatingOrder.indexOf(department ?? "");
    return rank === -1 ? seatingOrder.length : rank;
  };

  return (first: Occupant, second: Occupant) => seatingRank(first) - seatingRank(second);
};
