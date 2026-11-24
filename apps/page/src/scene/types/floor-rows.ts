import type { PlannedRoom } from "./planned-room";

/**
 * The team rooms of each row: the back row behind the hall, and the front row's rooms either side of
 * the reception.
 */
export interface FloorRows {
  back: PlannedRoom[];
  frontLeft: PlannedRoom[];
  frontRight: PlannedRoom[];
}
