/**
 * A spot along a sidewalk, `rotation` turning an object's +z towards the street, and `index` its order
 * along its edge.
 */
export interface CurbsideSpot {
  x: number;
  z: number;
  rotation: number;
  index: number;
}
