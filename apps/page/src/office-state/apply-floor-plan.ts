import type { FloorPlan } from "@agent-office/api";

import { createDeskState } from "./create-desk-state";
import type { OfficeState } from "./types/office-state";

/**
 * A desk still on the new plan keeps what it shows, moved to its new room; a desk the plan no longer
 * has is cleared away.
 */
export const applyFloorPlan = (state: OfficeState, floorPlan: FloorPlan) => ({
  ...state,
  rooms: floorPlan.rooms,
  coordinator: floorPlan.coordinator,
  assistant: floorPlan.assistant,
  desks: Object.fromEntries(
    floorPlan.occupants.map(occupant => {
      const desk = state.desks[occupant.id];
      const present = occupant.kind === "agent" || floorPlan.present.includes(occupant.id);

      return [occupant.id, desk ? { ...desk, occupant, present } : createDeskState(occupant, present)];
    })
  )
});
