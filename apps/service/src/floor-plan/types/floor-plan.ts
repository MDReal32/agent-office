import type { Occupant } from "./occupant";
import type { Room } from "./room";

export interface FloorPlan {
  rooms: Room[];
  occupants: Occupant[];
}
