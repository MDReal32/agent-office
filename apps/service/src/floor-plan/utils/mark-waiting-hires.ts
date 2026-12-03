import type { FloorPlan } from "@agent-office/api";

import type { Hire } from "../../hiring/types/hire";

/**
 * Marks each agent still waiting for its pull request with it, so its desk shows it is being hired.
 */
export const markWaitingHires = (plan: FloorPlan, hires: Hire[]) =>
  ({
    ...plan,
    occupants: plan.occupants.map(occupant => {
      const hire = hires.find(({ agent }) => agent.id === occupant.id);
      return hire ? { ...occupant, hiring: hire.pullRequest } : occupant;
    })
  }) satisfies FloorPlan;
