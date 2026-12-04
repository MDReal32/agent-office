import type { FacilityKind } from "./facility-kind";
import type { PlannedRoom } from "./planned-room";

/**
 * One space in a row before it is placed: a team room or a shared space, and how wide it will be.
 */
export interface RowSlot {
  width: number;
  planned: PlannedRoom | null;
  facility: FacilityKind | null;
}
