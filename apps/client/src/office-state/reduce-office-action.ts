import { createOfficeState } from "./create-office-state";
import { reduceOfficeEvent } from "./reduce-office-event";
import type { OfficeAction } from "./types/office-action";
import type { OfficeState } from "./types/office-state";

export const reduceOfficeAction = (state: OfficeState | null, action: OfficeAction) => {
  if (action.kind === "reset") {
    return createOfficeState(action.floorPlan);
  }
  if (!state) {
    return state;
  }

  return action.events.reduce(reduceOfficeEvent, state);
};
