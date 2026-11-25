import type { PlanUpdatedEvent } from "@example-org/office-api";

import type { OfficeState } from "./types/office-state";

/**
 * Shows someone's task list as it stands now, or drops it when it is empty.
 */
export const setPlan = (state: OfficeState, { actorId, items }: PlanUpdatedEvent) => {
  const plans = Object.fromEntries(Object.entries(state.plans).filter(([id]) => id !== actorId));

  return { ...state, plans: items.length > 0 ? { ...plans, [actorId]: items } : plans };
};
