import type { HallOpening } from "./hall-opening";

/**
 * Where a room or shared space stands: `x` and `z` are its centre in world units, and `rotation` turns
 * it so the +z side of its own frame, where `opening` is, faces the hall.
 */
export interface SpaceFootprint {
  x: number;
  z: number;
  width: number;
  depth: number;
  rotation: number;
  opening: HallOpening;
}
