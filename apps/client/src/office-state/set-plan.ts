import type { PlanUpdatedEvent } from "@agent-office/api";

import type { OfficeState } from "./types/office-state";

/**
 * Shows someone's task list as it stands now, or drops it when it is empty.
 */
export const setPlan = (state: OfficeState, { actorId, items }: PlanUpdatedEvent) => {
  const plans = new Map(state.plans);
  plans.delete(actorId);
  if (items.length > 0) {
    plans.set(actorId, items);
  }

  return { ...state, plans };
};
