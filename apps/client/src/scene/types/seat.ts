import type { FloorSpot } from "./floor-spot";

/**
 * Where a desk stands and which way its occupant faces: a `rotation` of 0 faces -z.
 */
export interface Seat extends FloorSpot {
  rotation: number;
}
