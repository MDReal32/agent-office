import type { DeskState } from "./types/desk-state";
import type { OfficeState } from "./types/office-state";

/**
 * Returns the state unchanged when no desk has that id, so an event about someone the floor plan never
 * seated draws nothing instead of inventing a desk.
 */
export const updateDesk = (state: OfficeState, occupantId: string, change: (desk: DeskState) => DeskState) => {
  const desk = state.desks.get(occupantId);
  if (!desk) {
    return state;
  }

  return { ...state, desks: new Map(state.desks).set(occupantId, change(desk)) };
};
