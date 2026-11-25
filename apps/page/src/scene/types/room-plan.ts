import type { FloorSpot } from "./floor-spot";
import type { Seat } from "./seat";

/**
 * A room's size and what stands in it, from the room's own centre with its door on the +z side.
 */
export interface RoomPlan {
  width: number;
  depth: number;
  seats: Seat[];
  lounge: FloorSpot | null;
}
