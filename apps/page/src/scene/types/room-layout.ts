import type { Room } from "@example-org/office-api";

import type { DeskLayout } from "./desk-layout";

/**
 * A room's footprint on the floor, in world units: `x` and `z` are its centre.
 */
export interface RoomLayout {
  room: Room;
  x: number;
  z: number;
  width: number;
  depth: number;
  desks: DeskLayout[];
}
