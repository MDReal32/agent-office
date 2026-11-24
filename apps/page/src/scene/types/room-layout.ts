import type { Room } from "@example-org/office-api";

import type { DeskLayout } from "./desk-layout";
import type { FloorSpot } from "./floor-spot";

/**
 * A room placed on the floor. `x` and `z` are its centre in world units and `rotation` turns it so
 * its door faces the hall. Desks are in world units; `lounge` is in the room's own frame, door at +z.
 */
export interface RoomLayout {
  room: Room;
  x: number;
  z: number;
  width: number;
  depth: number;
  rotation: number;
  desks: DeskLayout[];
  lounge: FloorSpot | null;
}
