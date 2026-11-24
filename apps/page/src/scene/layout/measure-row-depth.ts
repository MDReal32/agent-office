import { POD_DEPTH, ROOM_PADDING } from "../const";
import type { PlannedRoom } from "../types/planned-room";

/**
 * How deep a row runs from the hall to the outer wall: as deep as its deepest room, and never shallower
 * than a one-pod room, so a row of only shared spaces still has floor.
 */
export const measureRowDepth = (row: PlannedRoom[]) =>
  Math.max(POD_DEPTH + 2 * ROOM_PADDING, ...row.map(({ plan }) => plan.depth));
