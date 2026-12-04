import type { PlannedRoom } from "../types/planned-room";
import type { RowSlot } from "../types/row-slot";

export const roomSlot = (planned: PlannedRoom) =>
  ({ width: planned.plan.width, planned, facility: null }) satisfies RowSlot;
