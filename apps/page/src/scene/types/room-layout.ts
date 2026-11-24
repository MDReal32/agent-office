import type { Room } from "@example-org/office-api";

import type { DeskLayout } from "./desk-layout";
import type { FloorSpot } from "./floor-spot";
import type { SpaceFootprint } from "./space-footprint";

/**
 * A team room placed on the floor. Desks are in world units; `lounge` is in the room's own frame.
 */
export interface RoomLayout extends SpaceFootprint {
  room: Room;
  desks: DeskLayout[];
  lounge: FloorSpot | null;
}
